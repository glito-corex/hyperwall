// Barre d'onglets en haut de la fenêtre.
use crate::{button::button, ui::{HyperWall, Tab}};
use gpui::{prelude::*, *};

pub fn hotbar(view: &HyperWall, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;
    let tabs = [
        (Tab::Wallpaper, t.t("Fond d'écran", "Wallpaper")),
        (Tab::Icons, t.t("Icônes", "Icons")),
        (Tab::About, t.t("À propos", "About")),
    ];
    let mut bar = div().flex().gap_2();
    for (i, (tab, label)) in tabs.into_iter().enumerate() {
        bar = bar.child(button(("tab", i), label, t, view.tab == tab).on_click(cx.listener(
            move |this, _, _, cx| {
                this.tab = tab;
                this.status = None;
                cx.notify();
            },
        )));
    }
    bar
}
