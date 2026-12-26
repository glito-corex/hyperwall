// Installateur de HyperWall (pour ceux qui ne passent pas par l'onglet plugins).
// Installe pour l'utilisateur courant : aucun droit administrateur.
#![windows_subsystem = "windows"]

use gpui::{prelude::*, *};
use std::{os::windows::ffi::OsStrExt, path::PathBuf, process::Command};
use windows::{
    core::{Interface, PCWSTR},
    Win32::System::Com::*,
    Win32::UI::Shell::{IShellLinkW, ShellLink},
};

const APP: &[u8] = include_bytes!(env!("HYPERWALL_EXE"));
const INFO: &str = include_str!("../../data/info.inf");
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\HyperWall";

fn info(key: &str) -> &'static str {
    INFO.lines()
        .find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix(':'))
        .map(|v| v.trim().trim_end_matches(';').trim().trim_matches(['{', '}']).trim())
        .unwrap_or("")
}

fn install_dir() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join(r"Programs\HyperWall"))
}

fn shortcut(target: &PathBuf, lnk: &PathBuf) -> windows::core::Result<()> {
    let wide = |p: &PathBuf| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(PCWSTR(wide(target).as_ptr()))?;
        link.cast::<IPersistFile>()?.Save(PCWSTR(wide(lnk).as_ptr()), true)
    }
}

fn install() -> Result<PathBuf, String> {
    let dir = install_dir().ok_or("Dossier d'installation introuvable")?;
    let exe = dir.join("hyperwall.exe");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(&exe, APP).map_err(|e| format!("Ferme HyperWall puis réessaie ({e})"))?;

    let menu = dirs::data_dir()
        .ok_or("Menu Démarrer introuvable")?
        .join(r"Microsoft\Windows\Start Menu\Programs\HyperWall.lnk");
    let (target, lnk) = (exe.clone(), menu);
    std::thread::spawn(move || shortcut(&target, &lnk).map_err(|e| e.message()))
        .join()
        .map_err(|_| "Raccourci impossible".to_string())??;

    let (key, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .create_subkey(UNINSTALL_KEY)
        .map_err(|e| e.to_string())?;
    let uninstall = format!("\"{}\" --remove-install", exe.display());
    let size_kb = (APP.len() / 1024) as u32;
    let set = || -> std::io::Result<()> {
        key.set_value("DisplayName", &"HyperWall")?;
        key.set_value("DisplayVersion", &info("version"))?;
        key.set_value("Publisher", &info("fondation"))?;
        key.set_value("URLInfoAbout", &info("github"))?;
        key.set_value("DisplayIcon", &exe.display().to_string())?;
        key.set_value("UninstallString", &uninstall)?;
        key.set_value("EstimatedSize", &size_kb)?;
        key.set_value("NoModify", &1u32)?;
        key.set_value("NoRepair", &1u32)
    };
    set().map_err(|e| e.to_string())?;
    Ok(exe)
}

struct Setup {
    message: String,
    installed: Option<PathBuf>,
}

fn button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px_4()
        .py_2()
        .rounded_md()
        .bg(rgb(0x4cc2ff))
        .text_color(rgb(0x000000))
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
        .child(label)
}

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let action = match &self.installed {
            None => button("install", "Installer").on_click(cx.listener(|this, _, _, cx| {
                match install() {
                    Ok(exe) => {
                        this.installed = Some(exe);
                        this.message = "Installation terminée.".into();
                    }
                    Err(e) => this.message = e,
                }
                cx.notify();
            })),
            Some(_) => button("launch", "Lancer HyperWall").on_click(cx.listener(|this, _, _, cx| {
                if let Some(exe) = &this.installed {
                    let _ = Command::new(exe).spawn();
                    cx.quit();
                }
            })),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x202020))
            .text_color(rgb(0xffffff))
            .child(div().text_xl().child(format!("HyperWall {}", info("version"))))
            .child(format!("Fondation : {}", info("fondation")))
            .child(format!("GitHub : {}", info("github")))
            .child(format!("Mail : {}", info("mail")))
            .child(div().flex_1().child(self.message.clone()))
            .child(div().flex().justify_end().child(action))
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(480.), px(320.)), cx))),
            titlebar: Some(TitlebarOptions { title: Some("Installer HyperWall".into()), ..Default::default() }),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| {
            cx.new(|_| Setup { message: "Installation dans ton profil Windows.".into(), installed: None })
        })
        .expect("impossible d'ouvrir la fenêtre");
        cx.activate(true);
    });
}
