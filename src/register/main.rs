use crate::{background, ico, key, read, write};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};

pub fn data_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join(key::APP_DIR)
}

/// Remet les icônes et le fond d'écran d'origine (utilisé avant « Supprimer »).
pub fn restore_all() {
    let mut failed = Vec::new();
    for row in read::backup() {
        let done = match row[0].as_str() {
            "icon" => ico::restore_row(&row),
            "wall" => background::restore_row(&row),
            _ => Ok(()),
        };
        if done.is_err() {
            failed.push(row);
        }
    }
    ico::refresh_shell();
    // On garde ce qui a échoué pour pouvoir réessayer.
    let _ = write::save_backup(&failed);
}

/// Désinstalle la version posée par setup.exe.
pub fn remove_install() {
    let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) else {
        return;
    };
    // Sécurité : on ne supprime que le dossier créé par setup.exe.
    if !dir.ends_with(r"Programs\HyperWall") {
        return;
    }
    if let Some(menu) = dirs::data_dir() {
        let _ = std::fs::remove_file(menu.join(r"Microsoft\Windows\Start Menu\Programs\HyperWall.lnk"));
    }
    let _ = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).delete_subkey_all(key::UNINSTALL_KEY);
    // Le programme ne peut pas s'effacer lui-même : cmd le fait juste après.
    let _ = Command::new("cmd")
        .raw_arg(format!("/c ping -n 3 127.0.0.1 >nul & rmdir /s /q \"{}\"", dir.display()))
        .current_dir(std::env::temp_dir())
        .creation_flags(0x0800_0000) // sans fenêtre
        .spawn();
}
