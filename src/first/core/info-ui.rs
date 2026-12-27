// Onglet Infos : application, données, raccourcis clavier et liens.
use crate::{
    assets::icon,
    button::{button, icon_button},
    layout::{set_follow, Theme},
    library,
    link::info,
    ui::{HyperWall, Tab},
};
use gpui::{prelude::*, *};

fn title(text: &'static str, t: &Theme) -> Div {
    div().pt_2().font_weight(FontWeight::BOLD).text_color(t.text2).child(text)
}

fn row(name: &'static str, label: &'static str, t: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(t.card)
        .child(icon(name, 18., t.accent))
        .child(div().flex_1().child(label))
}

fn value(text: impl Into<SharedString>, t: &Theme) -> Div {
    div().text_color(t.text2).child(text.into())
}

pub fn view(view: &HyperWall, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;
    let github = info("github");
    let short = github.trim_start_matches("https://github.com/");
    let follow = t.follow;

    let left = div()
        .id("info-left")
        .flex()
        .flex_col()
        .flex_1()
        .gap_1()
        .p_4()
        .overflow_y_scroll()
        .child(title("APPLICATION", t))
        .child(row("tag", "Version", t).child(value(info("version"), t)))
        .child(row("building", t.t("Fondation", "Foundation"), t).child(value(info("fondation"), t)))
        .child(row("link", "GitHub", t).child(value(short, t)))
        .child(row("mail", "Mail", t).child(value(info("mail"), t)))
        .child(title(t.t("FONCTIONNALITÉS", "FEATURES"), t))
        .child(
            row("image", t.t("Fond d'écran", "Wallpaper"), t)
                .id("go-wall")
                .cursor_pointer()
                .child(value(t.t("Bibliothèque, favoris et position  ›", "Library, favorites and position  ›"), t))
                .on_click(cx.listener(|this, _, _, cx| this.open_tab(Tab::Wallpaper, cx))),
        )
        .child(
            row("grid", t.t("Icônes", "Icons"), t)
                .id("go-icons")
                .cursor_pointer()
                .child(value(t.t("Icône d'un raccourci, jamais le .exe  ›", "Shortcut icons, never the .exe  ›"), t))
                .on_click(cx.listener(|this, _, _, cx| this.open_tab(Tab::Icons, cx))),
        )
        .child(title(t.t("DONNÉES ET APPARENCE", "DATA AND LOOK"), t))
        .child(
            row("folder", t.t("Bibliothèque de fonds", "Wallpaper library"), t).child(
                button("open-folder", t.t("Ouvrir le dossier", "Open folder"), t, false).on_click(cx.listener(
                    |_, _, _, cx| {
                        let folder = library::folder();
                        let _ = std::fs::create_dir_all(&folder);
                        cx.open_with_system(&folder);
                    },
                )),
            ),
        )
        .child(
            row("image", t.t("Cache des miniatures", "Thumbnail cache"), t).child(
                button("clear-cache", t.t("Vider le cache", "Clear cache"), t, false).on_click(cx.listener(
                    |this, _, _, cx| {
                        library::clear_cache();
                        this.thumbs.clear();
                        this.load_thumbs(cx);
                        cx.notify();
                    },
                )),
            ),
        )
        .child(
            row("monitor", t.t("Suivre le thème de Rusty Files", "Follow the Rusty Files theme"), t).child(
                button("follow", if follow { t.t("Activé", "On") } else { t.t("Désactivé", "Off") }, t, follow)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        set_follow(!follow);
                        // index.rs relit le thème au plus tard 1 seconde après.
                        this.theme.follow = !follow;
                        cx.notify();
                    })),
            ),
        )
        .child(title(t.t("RACCOURCIS CLAVIER", "KEYBOARD SHORTCUTS"), t))
        .child(row("keyboard", t.t("Changer d'onglet", "Switch tab"), t).child(value("Ctrl  1 / 2 / 3", t)))
        .child(row("search", t.t("Vider la recherche", "Clear search"), t).child(value("Ctrl  F", t)))
        .child(row("check", t.t("Appliquer le fond", "Apply wallpaper"), t).child(value(t.t("Ctrl  Entrée", "Ctrl  Enter"), t)));

    let line = || div().w_full().h(px(1.)).bg(t.border);
    let right = div()
        .flex()
        .flex_col()
        .flex_1()
        .gap_3()
        .p_8()
        .border_l_1()
        .border_color(t.border)
        .bg(t.panel)
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(img(view.logo.clone()).w(px(96.)).h(px(96.)))
                .child(
                    div()
                        .child(div().text_3xl().font_weight(FontWeight::BOLD).child("HyperWall"))
                        .child(value(format!("Version {}", info("version")), t)),
                ),
        )
        .child(value(t.t("Fonds d'écran et icônes de raccourcis, au même endroit.", "Wallpapers and shortcut icons in one place."), t))
        .child(line())
        .child(
            div()
                .flex()
                .gap_3()
                .child(
                    icon_button("open-github", "link", t.t("Ouvrir GitHub", "Open GitHub"), t, true)
                        .on_click(cx.listener(move |_, _, _, cx| cx.open_url(github))),
                )
                .child(
                    icon_button("copy-mail", "copy", t.t("Copier le mail", "Copy email"), t, false).on_click(cx.listener(
                        |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(info("mail").to_string()));
                            this.status = Some((this.theme.t("Mail copié.", "Email copied.").to_string(), false));
                            cx.notify();
                        },
                    )),
                ),
        )
        .child(line())
        .child(title(t.t("NOUVEAUTÉS", "WHAT'S NEW"), t))
        .child(div().text_color(t.accent).font_weight(FontWeight::BOLD).child(info("version")))
        .child(t.t("Première version de HyperWall.", "First version of HyperWall."));

    div().flex().flex_1().min_h(px(0.)).child(left).child(right)
}
