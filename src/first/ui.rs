// Fenêtre principale : état, tâches de fond, onglets Icônes et À propos.
use crate::{button::button, card::card, hotbar::hotbar, ico, layout::Theme, link::info, wallpaper_ui};
use gpui::{prelude::*, *};
use std::{collections::HashSet, ops::Range, path::PathBuf, sync::Arc};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Wallpaper,
    Icons,
    About,
}

pub struct HyperWall {
    pub theme: Theme,
    pub tab: Tab,
    /// Message à afficher, et vrai si c'est une erreur.
    pub status: Option<(String, bool)>,
    pub busy: bool,
    pub image: Option<PathBuf>,
    pub preview: Option<Arc<Image>>,
    pub style: usize,
    shortcuts: Vec<ico::Shortcut>,
    changed: HashSet<String>,
    selected: Option<usize>,
    blur_applied: Option<bool>,
}

fn changed_icons() -> HashSet<String> {
    crate::read::backup().into_iter().filter(|r| r[0] == "icon").map(|r| r[1].clone()).collect()
}

impl HyperWall {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            tab: Tab::Wallpaper,
            status: None,
            busy: false,
            image: None,
            preview: None,
            style: 0,
            shortcuts: ico::shortcuts(),
            changed: changed_icons(),
            selected: None,
            blur_applied: None,
        }
    }

    /// Lance un travail lourd ou une boîte de dialogue hors du fil de l'interface.
    pub fn task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> T + Send + 'static,
        done: impl FnOnce(&mut Self, T) + 'static,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        let (tx, rx) = futures::channel::oneshot::channel();
        ico::sta(move || {
            let _ = tx.send(job());
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            let _ = this.update(cx, |view, cx| {
                view.busy = false;
                if let Ok(value) = result {
                    done(view, value);
                }
                view.changed = changed_icons();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn report(&mut self, result: Result<(), String>, ok: &'static str) {
        self.status = Some(match result {
            Ok(()) => (ok.to_string(), false),
            Err(e) => (e, true),
        });
    }

    fn change_icon(&mut self, cx: &mut Context<Self>, from_image: bool) {
        let Some(lnk) = self.selected.and_then(|i| self.shortcuts.get(i)).map(|s| s.path.clone()) else {
            return;
        };
        let done_msg = self.theme.t("Icône changée.", "Icon changed.");
        let admin = self.theme.t(
            "(les raccourcis communs à tous les utilisateurs demandent les droits administrateur)",
            "(shortcuts shared by all users need administrator rights)",
        );
        self.task(
            cx,
            move || -> Option<Result<(), String>> {
                let chosen = if from_image {
                    let file = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"])
                        .pick_file()?;
                    ico::image_to_ico(&file).map(|p| (p.to_string_lossy().into_owned(), 0))
                } else {
                    Ok(ico::pick_from_windows()?)
                };
                Some(chosen.and_then(|(icon, index)| ico::apply(&lnk, &icon, index)))
            },
            move |view, result| match result {
                Some(Ok(())) => view.status = Some((done_msg.to_string(), false)),
                Some(Err(e)) => view.status = Some((format!("{e} {admin}"), true)),
                None => {}
            },
        );
    }

    fn icons(&self, cx: &mut Context<Self>) -> Div {
        let t = &self.theme;
        let actions = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(button("pick-dll", t.t("Icône Windows / DLL / ICO…", "Windows / DLL / ICO icon…"), t, true)
                .on_click(cx.listener(|this, _, _, cx| this.change_icon(cx, false))))
            .child(button("pick-img", t.t("Depuis une image…", "From a picture…"), t, false)
                .on_click(cx.listener(|this, _, _, cx| this.change_icon(cx, true))))
            .child(button("restore-one", t.t("Restaurer", "Restore"), t, false).on_click(cx.listener(
                |this, _, _, cx| {
                    let Some(lnk) = this.selected.and_then(|i| this.shortcuts.get(i)).map(|s| s.path.clone()) else {
                        return;
                    };
                    let msg = this.theme.t("Icône d'origine remise.", "Original icon restored.");
                    this.task(cx, move || ico::restore(&lnk), move |v, r| v.report(r, msg));
                },
            )))
            .child(button("refresh", t.t("Actualiser", "Refresh"), t, false).on_click(cx.listener(
                |this, _, _, cx| {
                    this.shortcuts = ico::shortcuts();
                    this.selected = None;
                    cx.notify();
                },
            )));

        let list = uniform_list(
            "shortcuts",
            self.shortcuts.len(),
            cx.processor(|this, range: Range<usize>, _, cx| {
                range
                    .map(|i| {
                        let t = &this.theme;
                        let item = &this.shortcuts[i];
                        let tag = if this.changed.contains(item.path.to_string_lossy().as_ref()) {
                            t.t("modifiée", "changed")
                        } else {
                            ""
                        };
                        let selected = this.selected == Some(i);
                        div()
                            .id(("row", i))
                            .flex()
                            .justify_between()
                            .w_full()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .when(selected, |d| d.bg(t.accent).text_color(t.accent_text))
                            .when(!selected, |d| d.hover(|s| s.bg(t.hover)))
                            .child(item.name.clone())
                            .child(div().child(tag))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected = Some(i);
                                cx.notify();
                            }))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1();

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .gap_3()
            .child(div().text_color(t.text2).child(t.t(
                "Choisis un raccourci. Seul le raccourci change, jamais le .exe.",
                "Pick a shortcut. Only the shortcut changes, never the .exe.",
            )))
            .child(actions)
            .child(card(t).flex_1().min_h(px(0.)).child(list))
    }

    fn about(&self) -> Div {
        let t = &self.theme;
        card(t)
            .child(div().text_xl().child("HyperWall"))
            .child(format!("Version : {}", info("version")))
            .child(format!("{} : {}", t.t("Fondation", "Foundation"), info("fondation")))
            .child(format!("GitHub : {}", info("github")))
            .child(format!("Mail : {}", info("mail")))
    }
}

impl Render for HyperWall {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.blur_applied != Some(self.theme.blur) {
            self.blur_applied = Some(self.theme.blur);
            window.set_background_appearance(if self.theme.blur {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Opaque
            });
        }
        let t = self.theme.clone();
        let page = match self.tab {
            Tab::Wallpaper => wallpaper_ui::view(self, cx),
            Tab::Icons => self.icons(cx),
            Tab::About => self.about(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(t.window)
            .text_color(t.text)
            .font_family(SharedString::from(t.font.clone()))
            .text_size(px(t.text_size))
            .child(hotbar(self, cx))
            .child(page)
            .when_some(self.status.clone(), |d, (message, error)| {
                d.child(div().text_color(if error { t.danger } else { t.text2 }).child(message))
            })
    }
}
