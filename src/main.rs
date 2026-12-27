// HyperWall : fonds d'écran et icônes, plugin pour rustyfiles.
#![windows_subsystem = "windows"]

#[path = "background/background.rs"]
mod background;
#[path = "background/library.rs"]
mod library;
#[path = "layout/assets.rs"]
mod assets;
#[path = "first/core/icons-ui.rs"]
mod icons_ui;
#[path = "first/core/info-ui.rs"]
mod info_ui;
#[path = "background/ico.rs"]
mod ico;
#[path = "first/core/wallpaper-ui.rs"]
mod wallpaper_ui;
#[path = "first/index.rs"]
mod index;
#[path = "first/link.rs"]
mod link;
#[path = "first/ui.rs"]
mod ui;
#[path = "layout/button.rs"]
mod button;
#[path = "layout/card.rs"]
mod card;
#[path = "layout/hotbar.rs"]
mod hotbar;
#[path = "layout/layout.rs"]
mod layout;
#[path = "register/key.rs"]
mod key;
#[path = "register/main.rs"]
mod register;
#[path = "register/read.rs"]
mod read;
#[path = "register/write.rs"]
mod write;

fn main() {
    // rustyfiles peut ajouter d'autres arguments : on ignore ceux qu'on ne connaît pas.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned());

    if args.iter().any(|a| a == "--uninstall") {
        register::restore_all();
        return;
    }
    if args.iter().any(|a| a == "--remove-install") {
        register::restore_all();
        register::remove_install();
        return;
    }
    index::run(value("--theme"), value("--lang"));
}
