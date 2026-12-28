// Fenêtre principale : état, travaux de fond et clavier. Un fichier par onglet dans first/core.
use crate::{assets, hotbar::hotbar, ico, icons_ui, info_ui, layout::Theme, library, wallpaper_ui};
use futures::{channel::mpsc, StreamExt};
use gpui::{prelude::*, *};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Wallpaper,
    Icons,
    Info,
}

pub struct HyperWall {
    pub theme: Theme,
    pub tab: Tab,
    /// Message à afficher, et vrai si c'est une erreur.
    pub status: Option<(String, bool)>,
    pub busy: bool,
    pub logo: Arc<Image>,
    pub search: String,
    focus: FocusHandle,
    focused_once: bool,
    blur_applied: Option<bool>,

    pub walls: Vec<PathBuf>,
    pub thumbs: HashMap<PathBuf, PathBuf>,
    pub favorites: Vec<PathBuf>,
    pub recents: Vec<PathBuf>,
    /// 0 : tous, 1 : récents, 2 : favoris (fonds) ou modifiés (icônes).
    pub filter: usize,
    pub selected_wall: Option<PathBuf>,
    pub dimensions: Option<(u32, u32)>,
    pub style: usize,

    pub shortcuts: Vec<ico::Shortcut>,
    pub icons: HashMap<PathBuf, Arc<Image>>,
    pub changed: HashSet<PathBuf>,
    pub recent_icons: Vec<PathBuf>,
    pub selected_icon: Option<PathBuf>,
}

fn changed_icons() -> HashSet<PathBuf> {
    crate::read::backup().into_iter().filter(|r| r[0] == "icon").map(|r| PathBuf::from(&r[1])).collect()
}

pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

impl HyperWall {
    pub fn new(theme: Theme, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            theme,
            tab: Tab::Wallpaper,
            status: None,
            busy: false,
            logo: assets::logo_image(),
            search: String::new(),
            focus: cx.focus_handle(),
            focused_once: false,
            blur_applied: None,
            walls: library::walls(),
            thumbs: HashMap::new(),
            favorites: library::list("favorites.txt"),
            recents: library::list("recents.txt"),
            filter: 0,
            selected_wall: None,
            dimensions: None,
            style: 0,
            shortcuts: ico::shortcuts(),
            icons: HashMap::new(),
            changed: changed_icons(),
            recent_icons: library::list("recent-icons.txt"),
            selected_icon: None,
        };
        view.load_thumbs(cx);
        view.load_icons(view.shortcuts.iter().map(|s| s.path.clone()).collect(), cx);
        if let Some(first) = view.walls.first().cloned() {
            view.select_wall(first);
        }
        view
    }

    /// Les miniatures arrivent une par une : une seule grande image en mémoire à la fois.
    pub fn load_thumbs(&mut self, cx: &mut Context<Self>) {
        let todo = self.walls.clone();
        let (tx, mut rx) = mpsc::unbounded();
        ico::sta(move || {
            for path in todo {
                if let Some(thumb) = library::thumbnail(&path) {
                    if tx.unbounded_send((path, thumb)).is_err() {
                        break;
                    }
                }
            }
        });
        cx.spawn(async move |this, cx| {
            while let Some((path, thumb)) = rx.next().await {
                let alive = this.update(cx, |view, cx| {
                    view.thumbs.insert(path, thumb);
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn load_icons(&mut self, todo: Vec<PathBuf>, cx: &mut Context<Self>) {
        let (tx, mut rx) = mpsc::unbounded();
        ico::sta(move || {
            for path in todo {
                if let Some(png) = ico::preview(&path) {
                    if tx.unbounded_send((path, png)).is_err() {
                        break;
                    }
                }
            }
        });
        cx.spawn(async move |this, cx| {
            while let Some((path, png)) = rx.next().await {
                let alive = this.update(cx, |view, cx| {
                    view.icons.insert(path, Arc::new(Image::from_bytes(ImageFormat::Png, png)));
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Lance un travail lourd ou une boîte de dialogue hors du fil de l'interface.
    pub fn task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> T + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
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
                view.changed = changed_icons();
                if let Ok(value) = result {
                    done(view, value, cx);
                }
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

    pub fn open_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.filter = 0;
        self.search.clear();
        self.status = None;
        cx.notify();
    }

    pub fn selected_name(&self) -> Option<String> {
        match self.tab {
            Tab::Wallpaper => self.selected_wall.as_deref().map(file_name),
            Tab::Icons => {
                let path = self.selected_icon.as_ref()?;
                Some(path.file_stem()?.to_string_lossy().into_owned())
            }
            Tab::Info => None,
        }
    }

    pub fn select_wall(&mut self, path: PathBuf) {
        self.dimensions = ::image::image_dimensions(&path).ok();
        self.selected_wall = Some(path);
    }

    pub fn apply_wall(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.selected_wall.clone() else { return };
        let style = self.style;
        let msg = self.theme.t("Fond d'écran changé.", "Wallpaper changed.");
        let target = path.clone();
        self.task(cx, move || crate::background::apply(&target, style), move |view, result, _| {
            if result.is_ok() {
                library::remember("recents.txt", &path);
                view.recents = library::list("recents.txt");
            }
            view.report(result, msg);
        });
    }

    pub fn add_walls(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            || rfd::FileDialog::new().add_filter("Images", &library::EXTENSIONS).pick_files(),
            |view, picked, cx| {
                let Some(paths) = picked else { return };
                library::add(&paths);
                view.walls = library::walls();
                view.load_thumbs(cx);
                if let Some(first) = paths.into_iter().next() {
                    view.select_wall(first);
                }
            },
        );
    }

    pub fn change_icon(&mut self, cx: &mut Context<Self>, from_image: bool) {
        let Some(lnk) = self.selected_icon.clone() else { return };
        let done_msg = self.theme.t("Icône changée.", "Icon changed.");
        let admin = self.theme.t(
            "(les raccourcis communs à tous les utilisateurs demandent les droits administrateur)",
            "(shortcuts shared by all users need administrator rights)",
        );
        let target = lnk.clone();
        self.task(
            cx,
            move || -> Option<Result<(), String>> {
                let chosen = if from_image {
                    let file = rfd::FileDialog::new().add_filter("Images", &library::EXTENSIONS).pick_file()?;
                    ico::image_to_ico(&file).map(|p| (p.to_string_lossy().into_owned(), 0))
                } else {
                    Ok(ico::pick_from_windows()?)
                };
                Some(chosen.and_then(|(icon, index)| ico::apply(&target, &icon, index)))
            },
            move |view, result, cx| match result {
                Some(Ok(())) => {
                    library::remember("recent-icons.txt", &lnk);
                    view.recent_icons = library::list("recent-icons.txt");
                    view.load_icons(vec![lnk], cx);
                    view.status = Some((done_msg.to_string(), false));
                }
                Some(Err(e)) => view.status = Some((format!("{e} {admin}"), true)),
                None => {}
            },
        );
    }

    /// Ctrl+1/2/3 : onglets. Ctrl+F : vider la recherche. Ctrl+Entrée : appliquer. Taper : rechercher.
    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.control && !key.modifiers.alt {
            match key.key.as_str() {
                "1" => self.open_tab(Tab::Wallpaper, cx),
                "2" => self.open_tab(Tab::Icons, cx),
                "3" => self.open_tab(Tab::Info, cx),
                "f" => self.search.clear(),
                "enter" if self.tab == Tab::Wallpaper => self.apply_wall(cx),
                _ => return,
            }
        } else if self.tab != Tab::Info {
            match key.key.as_str() {
                "backspace" => {
                    self.search.pop();
                }
                "escape" => self.search.clear(),
                "space" => self.search.push(' '),
                _ => match &key.key_char {
                    Some(text) => self.search.extend(text.chars().filter(|c| !c.is_control())),
                    None => return,
                },
            }
        }
        cx.notify();
    }
}

impl Render for HyperWall {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused_once {
            self.focused_once = true;
            window.focus(&self.focus);
        }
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
            Tab::Wallpaper => wallpaper_ui::view(self, window, cx),
            Tab::Icons => icons_ui::view(self, window, cx),
            Tab::Info => info_ui::view(self, cx),
        };
        let status = if self.busy {
            Some((t.t("Un instant…", "One moment…").to_string(), false))
        } else {
            self.status.clone()
        };
        div()
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .bg(t.window)
            .text_color(t.text)
            .font_family(SharedString::from(t.font.clone()))
            .text_size(px(t.text_size))
            .child(hotbar(self, cx))
            // Le suivi du clavier reste sous la barre de titre : sur toute la fenêtre,
            // il annulait le clic et empêchait de la déplacer.
            .child(div().track_focus(&self.focus).flex().flex_col().flex_1().min_h(px(0.)).child(page))
            .when_some(status, |d, (message, error)| {
                d.child(
                    div()
                        .flex_none()
                        .px_4()
                        .py_1()
                        .border_t_1()
                        .border_color(t.border)
                        .text_color(if error { t.danger } else { t.text2 })
                        .child(message),
                )
            })
    }
}
