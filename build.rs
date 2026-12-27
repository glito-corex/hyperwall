// Prépare le logo : un petit PNG pour l'interface et un .ico pour l'exe (ressource n° 1).
fn main() {
    println!("cargo:rerun-if-changed=logo/icon.png");
    let out = std::env::var("OUT_DIR").unwrap();
    let logo = image::open("logo/icon.png").expect("logo/icon.png manquant");
    logo.thumbnail(128, 128).save(format!("{out}/logo.png")).unwrap();
    let ico = format!("{out}/app.ico");
    logo.thumbnail(256, 256).save(&ico).unwrap();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new().set_icon_with_id(&ico, "1").compile().unwrap();
    }
}
