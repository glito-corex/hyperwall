// Fond d'écran : c'est Windows qui décode et affiche l'image.
// HyperWall peut être fermé ensuite, il ne consomme plus rien.
use crate::{read, register::data_dir, write};
use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path};

#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, flags: u32) -> i32;
}
const SPI_SETDESKWALLPAPER: u32 = 0x14;
const SPI_GETDESKWALLPAPER: u32 = 0x73;

/// (nom français, nom anglais, WallpaperStyle, TileWallpaper)
pub const STYLES: [(&str, &str, &str, &str); 6] = [
    ("Remplir", "Fill", "10", "0"),
    ("Ajuster", "Fit", "6", "0"),
    ("Étirer", "Stretch", "2", "0"),
    ("Centrer", "Center", "0", "0"),
    ("Mosaïque", "Tile", "0", "1"),
    ("Étendre", "Span", "22", "0"),
];

fn current() -> String {
    let mut buf = [0u16; 1024];
    unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, buf.as_mut_ptr().cast(), 0) };
    let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
    String::from_utf16_lossy(&buf[..len])
}

fn set_raw(path: &str, style: &str, tile: &str) -> Result<(), String> {
    write::desktop_value("WallpaperStyle", style)?;
    write::desktop_value("TileWallpaper", tile)?;
    let mut wide: Vec<u16> = std::ffi::OsStr::new(path).encode_wide().chain([0]).collect();
    let ok = unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, wide.as_mut_ptr().cast(), 3) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

pub fn apply(image_path: &Path, style: usize) -> Result<(), String> {
    let mut path = image_path.to_path_buf();
    // Windows ne sait pas toujours lire le WebP : on le convertit en PNG.
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("webp")) {
        let png = data_dir().join("wallpaper.png");
        std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
        image::open(&path).and_then(|i| i.save(&png)).map_err(|e| e.to_string())?;
        path = png;
    }
    let previous_style = format!("{}|{}", read::desktop_value("WallpaperStyle"), read::desktop_value("TileWallpaper"));
    write::remember("wall", "desktop", &current(), &previous_style)?;
    let (_, _, s, t) = STYLES[style];
    set_raw(&path.to_string_lossy(), s, t)
}

pub fn restore_row(row: &[String]) -> Result<(), String> {
    let (style, tile) = row[3].split_once('|').unwrap_or(("10", "0"));
    set_raw(&row[2], style, tile)
}

pub fn restore() -> Result<(), String> {
    let mut rows = read::backup();
    let Some(i) = rows.iter().position(|r| r[0] == "wall") else {
        return Ok(());
    };
    restore_row(&rows[i])?;
    rows.remove(i);
    write::save_backup(&rows)
}

/// Petite miniature PNG : on ne garde jamais l'image 8K en mémoire.
pub fn thumbnail(path: &Path) -> Result<Vec<u8>, String> {
    let small = image::open(path).map_err(|e| e.to_string())?.thumbnail(480, 270);
    let mut out = std::io::Cursor::new(Vec::new());
    small.write_to(&mut out, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}
