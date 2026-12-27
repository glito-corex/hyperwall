// Barre de titre : logo, onglets, sélection, « Appliquer » et boutons de fenêtre.
use crate::{assets::icon, button::button, ui::{HyperWall, Tab}};
use gpui::{prelude::*, *};

fn control(name: &'static str, area: WindowControlArea, hover: Rgba, color: Rgba) -> impl IntoElement {
    div()
        .id(name)
        .flex()
        .items_center()
        .justify_center()
        .w(px(46.))
        .h_full()
        .hover(move |s| s.bg(hover))
        .window_control_area(area)
        .child(icon(name, 14., color))
}

fn drag() -> Div {
    div().flex_1().h_full().window_control_area(WindowControlArea::Drag)
}

pub fn hotbar(view: &HyperWall, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;
    let mut bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h(px(54.))
        .pl_4()
        .border_b_1()
        .border_color(t.border)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .h_full()
                .pr_4()
                .window_control_area(WindowControlArea::Drag)
                .child(img(view.logo.clone()).w(px(30.)).h(px(30.)))
                .child(div().text_xl().font_weight(FontWeight::BOLD).child("HyperWall")),
        );
    let tabs = [(Tab::Wallpaper, t.t("Fond d'écran", "Wallpaper")), (Tab::Icons, t.t("Icônes", "Icons")), (Tab::Info, "Infos")];
    for (i, (tab, label)) in tabs.into_iter().enumerate() {
        let active = view.tab == tab;
        bar = bar.child(
            div()
                .id(("tab", i))
                .flex()
                .items_center()
                .h_full()
                .px_4()
                .border_b_2()
                .border_color(if active { t.accent } else { rgba(0) })
                .text_color(if active { t.text } else { t.text2 })
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .hover(|s| s.bg(t.hover))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.open_tab(tab, cx))),
        );
    }
    bar = bar.child(drag());
    if let Some(name) = view.selected_name() {
        bar = bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .max_w(px(260.))
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .border_1()
                    .border_color(t.border)
                    .bg(t.card)
                    .child(div().flex_none().w(px(8.)).h(px(8.)).rounded_full().bg(t.accent))
                    .child(div().truncate().child(name)),
            )
            .child(drag());
    }
    if view.tab == Tab::Wallpaper && view.selected_wall.is_some() {
        bar = bar.child(
            button("apply-top", t.t("Appliquer", "Apply"), t, true).on_click(cx.listener(|this, _, _, cx| this.apply_wall(cx))),
        );
    }
    bar.child(
        div()
            .flex()
            .h_full()
            .child(control("min", WindowControlArea::Min, t.hover, t.text))
            .child(control("max", WindowControlArea::Max, t.hover, t.text))
            .child(control("close", WindowControlArea::Close, rgba(0xc42b1cff), t.text)),
    )
}
