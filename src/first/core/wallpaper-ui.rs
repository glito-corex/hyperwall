// Onglet Fond d'écran : bibliothèque en grille, aperçu et position à droite.
use crate::{
    assets::icon,
    background,
    button::{button, icon_button},
    card::card,
    layout::Theme,
    library,
    ui::{file_name, HyperWall},
};
use gpui::{prelude::*, *};
use std::{ops::Range, path::PathBuf};

pub const SIDE: f32 = 360.;
const CELL: f32 = 180.;

/// Barre de recherche : la saisie au clavier est gérée par la fenêtre.
pub fn search_box(search: &str, placeholder: &'static str, t: &Theme) -> Div {
    let (text, color) = if search.is_empty() { (placeholder.to_string(), t.text2) } else { (format!("{search}|"), t.text) };
    div()
        .flex()
        .flex_1()
        .min_w(px(120.))
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(if search.is_empty() { t.border } else { t.accent })
        .child(icon("search", 16., t.text2))
        .child(div().truncate().text_color(color).child(text))
}

pub fn filters(view: &HyperWall, names: [&'static str; 3], cx: &mut Context<HyperWall>) -> Vec<Stateful<Div>> {
    let t = &view.theme;
    names
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            button(("filter", i), name, t, view.filter == i).on_click(cx.listener(move |this, _, _, cx| {
                this.filter = i;
                cx.notify();
            }))
        })
        .collect()
}

pub fn columns(window: &Window, cell: f32) -> usize {
    let free = f32::from(window.viewport_size().width) - SIDE - 40.;
    ((free + 12.) / (cell + 12.)).floor().max(1.) as usize
}

fn visible(view: &HyperWall) -> Vec<PathBuf> {
    let search = view.search.to_lowercase();
    let source = match view.filter {
        1 => &view.recents,
        2 => &view.favorites,
        _ => &view.walls,
    };
    source.iter().filter(|p| file_name(p).to_lowercase().contains(&search)).cloned().collect()
}

fn tile(view: &HyperWall, path: PathBuf, id: usize, cx: &mut Context<HyperWall>) -> Stateful<Div> {
    let t = &view.theme;
    let selected = view.selected_wall.as_ref() == Some(&path);
    let name = file_name(&path);
    let thumb = view.thumbs.get(&path).cloned();
    div()
        .id(("wall", id))
        .relative()
        .flex_none()
        .w(px(CELL))
        .h(px(112.))
        .rounded_md()
        .overflow_hidden()
        .border_2()
        .border_color(if selected { t.accent } else { t.border })
        .bg(t.card)
        .cursor_pointer()
        .when_some(thumb, |d, thumb| d.child(img(thumb).size_full().object_fit(ObjectFit::Cover)))
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .w_full()
                .px_2()
                .bg(rgba(0x000000a0))
                .text_color(rgb(0xffffff))
                .child(div().truncate().child(name)),
        )
        .when(selected, |d| {
            d.child(
                div()
                    .absolute()
                    .top_1()
                    .right_1()
                    .p_1()
                    .rounded_md()
                    .bg(t.accent)
                    .child(icon("check", 14., t.accent_text)),
            )
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.select_wall(path.clone());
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
    let Some(path) = view.selected_wall.clone() else {
        return panel.child(div().text_color(t.text2).child(t.t(
            "Clique sur « Ajouter » pour choisir tes premières images.",
            "Click “Add” to pick your first pictures.",
        )));
    };
    let favorite = view.favorites.contains(&path);
    let star_path = path.clone();
    let remove_path = path.clone();

    let preview = div()
        .relative()
        .w_full()
        .h(px(184.))
        .rounded_md()
        .overflow_hidden()
        .bg(t.card)
        .when_some(view.thumbs.get(&path).cloned(), |d, thumb| {
            d.child(img(thumb).size_full().object_fit(ObjectFit::Cover))
        })
        .child(
            div()
                .id("star")
                .absolute()
                .top_2()
                .right_2()
                .p_2()
                .rounded_md()
                .bg(if favorite { t.accent } else { rgba(0x000000a0) })
                .cursor_pointer()
                .child(icon("star", 16., rgb(0xffffff)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.favorites.contains(&star_path) {
                        this.favorites.retain(|p| p != &star_path);
                    } else {
                        this.favorites.insert(0, star_path.clone());
                    }
                    library::save("favorites.txt", &this.favorites);
                    cx.notify();
                })),
        );

    let size = view.dimensions.map(|(w, h)| format!("{w} × {h}")).unwrap_or_default();

    let mut positions = div().flex().flex_wrap().gap_2();
    for (i, (fr, en, _, _)) in background::STYLES.into_iter().enumerate() {
        let active = view.style == i;
        let color = if active { t.accent_text } else { t.text };
        positions = positions.child(
            div()
                .id(("style", i))
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .w(px(102.))
                .py_3()
                .rounded_md()
                .border_1()
                .border_color(if active { t.accent } else { t.border })
                .bg(if active { t.accent } else { t.card })
                .text_color(color)
                .cursor_pointer()
                .child(icon("monitor", 20., color))
                .child(t.t(fr, en))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.style = i;
                    cx.notify();
                })),
        );
    }

    panel
        .child(preview)
        .child(div().font_weight(FontWeight::BOLD).truncate().child(file_name(&path)))
        .child(
            div()
                .flex()
                .gap_2()
                .child(card(t).child(t.t("Image", "Picture")))
                .child(card(t).child(size)),
        )
        .child(div().font_weight(FontWeight::BOLD).child("Position"))
        .child(div().text_color(t.text2).child(t.t("Comment le fond remplit l'écran.", "How the picture fills the screen.")))
        .child(positions)
        .child(button("apply", t.t("Appliquer", "Apply"), t, true).on_click(cx.listener(|this, _, _, cx| this.apply_wall(cx))))
        .child(button("restore-wall", t.t("Restaurer l'ancien", "Restore previous"), t, false).on_click(cx.listener(
            |this, _, _, cx| {
                let msg = this.theme.t("Ancien fond d'écran remis.", "Previous wallpaper restored.");
                this.task(cx, background::restore, move |v, r, _| v.report(r, msg));
            },
        )))
        .child(
            div()
                .id("remove")
                .text_color(t.text2)
                .cursor_pointer()
                .child(t.t("Retirer de la bibliothèque", "Remove from library"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    library::remove(&remove_path);
                    this.walls = library::walls();
                    this.favorites = library::list("favorites.txt");
                    this.recents = library::list("recents.txt");
                    this.selected_wall = None;
                    cx.notify();
                })),
        )
}

pub fn view(view: &HyperWall, window: &Window, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;
    let cols = columns(window, CELL);
    let rows = visible(view).len().div_ceil(cols);
    let grid = uniform_list(
        "walls",
        rows,
        cx.processor(move |this, range: Range<usize>, _, cx| {
            let items = visible(this);
            range
                .map(|row| {
                    let mut line = div().flex().gap_3().pb_3();
                    for (i, path) in items.iter().enumerate().skip(row * cols).take(cols) {
                        line = line.child(tile(this, path.clone(), i, cx));
                    }
                    line
                })
                .collect::<Vec<_>>()
        }),
    )
    .flex_1();

    let names = [t.t("Tous", "All"), t.t("Récents", "Recent"), t.t("Favoris", "Favorites")];
    let top = div()
        .flex()
        .gap_2()
        .child(search_box(&view.search, t.t("Rechercher…", "Search…"), t))
        .children(filters(view, names, cx))
        .child(
            icon_button("add", "plus", t.t("Ajouter", "Add"), t, false)
                .on_click(cx.listener(|this, _, _, cx| this.add_walls(cx))),
        );

    div()
        .flex()
        .flex_1()
        .min_h(px(0.))
        .child(div().flex().flex_col().flex_1().min_w(px(0.)).gap_3().p_4().child(top).child(grid))
        .child(side(view, cx).id("wall-side").overflow_y_scroll())
}
