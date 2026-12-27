// Bibliothèque de fonds : des chemins (rien n'est copié), favoris, récents et cache des miniatures.
use crate::register::data_dir;
use std::{
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

pub const EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"];

pub fn folder() -> PathBuf {
    data_dir().join("library")
}

pub fn list(name: &str) -> Vec<PathBuf> {
    std::fs::read_to_string(data_dir().join(name))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect()
}

pub fn save(name: &str, paths: &[PathBuf]) {
    let text: String = paths.iter().map(|p| format!("{}\n", p.display())).collect();
    let _ = std::fs::create_dir_all(data_dir());
    let _ = std::fs::write(data_dir().join(name), text);
}

/// Met l'élément en tête de liste (30 au maximum).
pub fn remember(name: &str, path: &Path) {
    let mut items = list(name);
    items.retain(|p| p != path);
    items.insert(0, path.to_path_buf());
    items.truncate(30);
    save(name, &items);
}

/// Images ajoutées, plus celles déposées dans le dossier de la bibliothèque.
pub fn walls() -> Vec<PathBuf> {
    let _ = std::fs::create_dir_all(folder());
    let mut all = list("walls.txt");
    for entry in std::fs::read_dir(folder()).into_iter().flatten().flatten() {
        let path = entry.path();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if EXTENSIONS.contains(&ext.as_str()) && !all.contains(&path) {
            all.push(path);
        }
    }
    all.retain(|p| p.is_file());
    all
}

pub fn add(paths: &[PathBuf]) {
    let mut all = list("walls.txt");
    for path in paths {
        if !all.contains(path) {
            all.insert(0, path.clone());
        }
    }
    save("walls.txt", &all);
}

pub fn remove(path: &Path) {
    for name in ["walls.txt", "favorites.txt", "recents.txt"] {
        let mut items = list(name);
        items.retain(|p| p != path);
        save(name, &items);
    }
    // Un fichier posé dans le dossier de la bibliothèque est supprimé pour de bon.
    if path.starts_with(folder()) {
        let _ = std::fs::remove_file(path);
    }
}

/// Miniature 320 × 180, créée une fois puis relue depuis le disque.
pub fn thumbnail(path: &Path) -> Option<PathBuf> {
    let meta = std::fs::metadata(path).ok()?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    (path, meta.len(), meta.modified().ok()).hash(&mut hash);
    let dir = data_dir().join("thumbs");
    let out = dir.join(format!("{:016x}.jpg", hash.finish()));
    if !out.exists() {
        std::fs::create_dir_all(&dir).ok()?;
        let small = image::open(path).ok()?.resize_to_fill(320, 180, image::imageops::FilterType::Triangle);
        small.to_rgb8().save(&out).ok()?;
    }
    Some(out)
}

pub fn clear_cache() {
    let _ = std::fs::remove_dir_all(data_dir().join("thumbs"));
}
