use crate::{key, read, register::data_dir};

/// Mémorise la valeur d'origine une seule fois, avant le premier changement.
pub fn remember(kind: &str, target: &str, original: &str, extra: &str) -> Result<(), String> {
    let mut rows = read::backup();
    if rows.iter().any(|r| r[0] == kind && r[1] == target) {
        return Ok(());
    }
    rows.push(vec![kind.into(), target.into(), original.into(), extra.into()]);
    save_backup(&rows)
}

pub fn save_backup(rows: &[Vec<String>]) -> Result<(), String> {
    std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    let text: String = rows.iter().map(|r| r.join("\t") + "\n").collect();
    std::fs::write(read::backup_file(), text).map_err(|e| e.to_string())
}

pub fn desktop_value(name: &str, value: &str) -> Result<(), String> {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey_with_flags(key::DESKTOP_KEY, winreg::enums::KEY_SET_VALUE)
        .and_then(|k| k.set_value(name, &value))
        .map_err(|e| e.to_string())
}
