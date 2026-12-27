// Onglet Icônes : grille des raccourcis et panneau de droite.
use crate::{
    assets::icon,
    button::{button, icon_button},
    card::card,
    ico,
    ui::HyperWall,
    wallpaper_ui::{columns, filters, search_box, SIDE},
};
use gpui::{prelude::*, *};
use std::ops::Range;

const CELL: f32 = 130.;

fn visible(view: &HyperWall) -> Vec<ico::Shortcut> {
    let search = view.search.to_lowercase();
    let matches = |s: &&ico::Shortcut| s.name.to_lowercase().contains(&search);
    match view.filter {
        1 => view.shortcuts.iter().filter(|s| view.changed.contains(&s.path)).filter(matches).cloned().collect(),
        2 => view
            .recent_icons
            .iter()
            .filter_map(|p| view.shortcuts.iter().find(|s| &s.path == p))
            .filter(matches)
            .cloned()
            .collect(),
        _ => view.shortcuts.iter().filter(matches).cloned().collect(),
    }
}

fn tile(view: &HyperWall, item: ico::Shortcut, id: usize, cx: &mut Context<HyperWall>) -> Stateful<Div> {
    let t = &view.theme;
    let selected = view.selected_icon.as_ref() == Some(&item.path);
    let path = item.path.clone();
    div()
        .id(("shortcut", id))
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .w(px(CELL))
        .h(px(136.))
        .px_2()
        .rounded_lg()
        .border_2()
        .border_color(if selected { t.accent } else { t.border })
        .bg(t.card)
        .cursor_pointer()
        .hover(|s| s.bg(t.hover))
        .map(|d| match view.icons.get(&item.path) {
            Some(image) => d.child(img(image.clone()).w(px(64.)).h(px(64.))),
            None => d.child(icon("file", 64., t.text2)),
        })
        .child(div().w_full().text_center().truncate().child(item.name))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.selected_icon = Some(path.clone());
            this.status = None;
            cx.notify();
        }))
}

fn side(view: &HyperWall, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;
    let panel = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(SIDE))
        .gap_3()
        .p_4()
        .border_l_1()
        .border_color(t.border)
        .bg(t.panel);
    let selected = view.selected_icon.as_ref().and_then(|p| view.shortcuts.iter().find(|s| &s.path == p));
    let Some(item) = selected else {
        return panel.child(div().text_color(t.text2).child(t.t("Choisis un raccourci.", "Pick a shortcut.")));
    };
    let header = card(t)
        .items_center()
        .py_6()
        .map(|d| match view.icons.get(&item.path) {
            Some(image) => d.child(img(image.clone()).w(px(96.)).h(px(96.))),
            None => d.child(icon("file", 96., t.text2)),
        })
        .child(div().text_xl().font_weight(FontWeight::BOLD).text_center().child(item.name.clone()))
        .child(div().text_color(t.text2).text_center().child(t.t(
            "Seul le raccourci change, jamais le .exe.",
            "Only the shortcut changes, never the .exe.",
        )));
    let changed = view.changed.contains(&item.path);
    let lnk = item.path.clone();

    panel
        .child(header)
        .child(div().font_weight(FontWeight::BOLD).child(t.t("Changer l'icône", "Change icon")))
        .child(
            icon_button("pick-dll", "file", t.t("Icône Windows / DLL / ICO…", "Windows / DLL / ICO icon…"), t, true)
                .on_click(cx.listener(|this, _, _, cx| this.change_icon(cx, false))),
        )
        .child(
            icon_button("pick-img", "folder", t.t("Depuis une image…", "From a picture…"), t, false)
                .on_click(cx.listener(|this, _, _, cx| this.change_icon(cx, true))),
        )
        .child(
            button("restore-one", t.t("Restaurer", "Restore"), t, false)
                .when(!changed, |d| d.opacity(0.4))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let msg = this.theme.t("Icône d'origine remise.", "Original icon restored.");
                    let target = lnk.clone();
                    let reload = lnk.clone();
                    this.task(cx, move || ico::restore(&target), move |view, result, cx| {
                        view.load_icons(vec![reload], cx);
                        view.report(result, msg);
                    });
                })),
        )
}

pub fn view(view: &HyperWall, window: &Window, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;
    let cols = columns(window, CELL);
    let rows = visible(view).len().div_ceil(cols);
    let grid = uniform_list(
        "shortcuts",
        rows,
        cx.processor(move |this, range: Range<usize>, _, cx| {
            let items = visible(this);
            range
                .map(|row| {
                    let mut line = div().flex().gap_3().pb_3();
                    for (i, item) in items.iter().enumerate().skip(row * cols).take(cols) {
                        line = line.child(tile(this, item.clone(), i, cx));
                    }
                    line
                })
                .collect::<Vec<_>>()
        }),
    )
    .flex_1();

    let names = [t.t("Tous", "All"), t.t("Modifiés", "Changed"), t.t("Récents", "Recent")];
    let top = div()
        .flex()
        .gap_2()
        .child(search_box(&view.search, t.t("Rechercher un raccourci…", "Search a shortcut…"), t))
        .children(filters(view, names, cx))
        .child(icon_button("refresh", "refresh", t.t("Actualiser", "Refresh"), t, false).on_click(cx.listener(
            |this, _, _, cx| {
                this.shortcuts = ico::shortcuts();
                this.load_icons(this.shortcuts.iter().map(|s| s.path.clone()).collect(), cx);
                cx.notify();
            },
        )));

    div()
        .flex()
        .flex_1()
        .min_h(px(0.))
        .child(div().flex().flex_col().flex_1().min_w(px(0.)).gap_3().p_4().child(top).child(grid))
        .child(side(view, cx).id("icon-side").overflow_y_scroll())
}
