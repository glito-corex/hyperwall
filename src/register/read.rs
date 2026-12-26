use crate::{key, register::data_dir};
use std::path::PathBuf;

pub fn backup_file() -> PathBuf {
    data_dir().join("backup.tsv")
}

/// Chaque ligne : type, cible, valeur d'origine, complément.
pub fn backup() -> Vec<Vec<String>> {
    std::fs::read_to_string(backup_file())
        .unwrap_or_default()
        .lines()
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|f| f.len() == 4)
        .collect()
}

pub fn desktop_value(name: &str) -> String {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(key::DESKTOP_KEY)
        .and_then(|k| k.get_value(name))
        .unwrap_or_default()
}

/// Le fichier look.json de rustyfiles, donné par variable d'environnement
/// ou placé deux dossiers au-dessus du programme.
pub fn look_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("RUSTYFILES_LOOK") {
        return Some(p.into());
    }
    let exe = std::env::current_exe().ok()?;
    let p = exe.parent()?.parent()?.parent()?.join("look.json");
    p.exists().then_some(p)
}

pub fn look_json() -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(look_path()?).ok()?).ok()
}
