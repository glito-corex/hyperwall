// Icônes : on change seulement l'icône des RACCOURCIS (.lnk).
// Aucun .exe ni .dll n'est modifié.
use crate::{read, register::data_dir, write};
use std::{
    hash::{Hash, Hasher},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};
use windows::{
    core::{Interface, PCWSTR},
    Win32::System::Com::*,
    Win32::UI::Shell::{IShellLinkW, ShellLink},
};

#[link(name = "shell32")]
extern "system" {
    fn PickIconDlg(hwnd: isize, path: *mut u16, cch: u32, index: *mut i32) -> i32;
    fn SHChangeNotify(event: i32, flags: u32, a: *const std::ffi::c_void, b: *const std::ffi::c_void);
}

#[derive(Clone)]
pub struct Shortcut {
    pub name: String,
    pub path: PathBuf,
}

/// Exécute une action COM sur son propre fil, comme l'exige le shell Windows.
pub fn sta<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> std::thread::JoinHandle<T> {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        f()
    })
}

fn wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain([0]).collect()
}

/// Raccourcis du Bureau, du menu Démarrer et de la barre des tâches.
pub fn shortcuts() -> Vec<Shortcut> {
    let mut roots = Vec::new();
    roots.extend(dirs::desktop_dir());
    if let Some(p) = std::env::var_os("PUBLIC") {
        roots.push(PathBuf::from(p).join("Desktop"));
    }
    if let Some(p) = dirs::data_dir() {
        roots.push(p.join(r"Microsoft\Windows\Start Menu\Programs"));
        roots.push(p.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"));
    }
    if let Some(p) = std::env::var_os("ProgramData") {
        roots.push(PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    let mut out = Vec::new();
    while let Some(dir) = roots.pop() {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                roots.push(path);
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
                let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                out.push(Shortcut { name, path });
            }
        }
    }
    out.sort_by_key(|s| s.name.to_lowercase());
    out
}

fn edit<T>(lnk: &Path, save: bool, f: impl FnOnce(&IShellLinkW) -> windows::core::Result<T>) -> Result<T, String> {
    let path = wide(&lnk.to_string_lossy());
    let run = || -> windows::core::Result<T> {
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let file: IPersistFile = link.cast()?;
            file.Load(PCWSTR(path.as_ptr()), STGM_READ)?;
            let value = f(&link)?;
            if save {
                file.Save(PCWSTR(path.as_ptr()), true)?;
            }
            Ok(value)
        }
    };
    run().map_err(|e| e.message())
}

fn set(lnk: &Path, icon: &str, index: i32) -> Result<(), String> {
    let icon = wide(icon);
    edit(lnk, true, |link| unsafe { link.SetIconLocation(PCWSTR(icon.as_ptr()), index) })
}

/// À appeler depuis `sta`.
pub fn apply(lnk: &Path, icon: &str, index: i32) -> Result<(), String> {
    let (old, old_index) = edit(lnk, false, |link| unsafe {
        let mut buf = [0u16; 1024];
        let mut i = 0;
        link.GetIconLocation(&mut buf, &mut i)?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
        Ok((String::from_utf16_lossy(&buf[..len]), i))
    })?;
    write::remember("icon", &lnk.to_string_lossy(), &old, &old_index.to_string())?;
    set(lnk, icon, index)?;
    refresh_shell();
    Ok(())
}

pub fn restore_row(row: &[String]) -> Result<(), String> {
    let lnk = PathBuf::from(&row[1]);
    if !lnk.exists() {
        return Ok(());
    }
    let (old, index) = (row[2].clone(), row[3].parse().unwrap_or(0));
    sta(move || set(&lnk, &old, index)).join().unwrap_or_else(|_| Err("COM".into()))
}

pub fn restore(lnk: &Path) -> Result<(), String> {
    let mut rows = read::backup();
    let target = lnk.to_string_lossy();
    let Some(i) = rows.iter().position(|r| r[0] == "icon" && r[1] == target) else {
        return Ok(());
    };
    restore_row(&rows[i])?;
    rows.remove(i);
    refresh_shell();
    write::save_backup(&rows)
}

pub fn refresh_shell() {
    unsafe { SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null()) };
}

/// Fenêtre Windows « Changer d'icône » (DLL, EXE, ICO). À appeler depuis `sta`.
pub fn pick_from_windows() -> Option<(String, i32)> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let mut buf = [0u16; 1024];
    let start = wide(&format!(r"{root}\System32\imageres.dll"));
    buf[..start.len()].copy_from_slice(&start);
    let mut index = 0;
    if unsafe { PickIconDlg(0, buf.as_mut_ptr(), buf.len() as u32, &mut index) } == 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some((String::from_utf16_lossy(&buf[..len]), index))
}

/// Transforme une image (PNG, JPG...) en fichier .ico de 256 px.
pub fn image_to_ico(source: &Path) -> Result<PathBuf, String> {
    let small = image::open(source).map_err(|e| e.to_string())?.thumbnail(256, 256).to_rgba8();
    let mut canvas = image::RgbaImage::new(256, 256);
    let (x, y) = ((256 - small.width()) / 2, (256 - small.height()) / 2);
    image::imageops::overlay(&mut canvas, &small, x as i64, y as i64);
    // Le nom dépend du contenu : deux images différentes ne s'écrasent pas.
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    canvas.as_raw().hash(&mut hash);
    let dir = data_dir().join("icons");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let out = dir.join(format!("{:016x}.ico", hash.finish()));
    canvas.save_with_format(&out, image::ImageFormat::Ico).map_err(|e| e.to_string())?;
    Ok(out)
}
