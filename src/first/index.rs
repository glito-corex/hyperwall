// Ouvre la fenêtre et suit les changements de thème.
use crate::{assets::Assets, layout::Theme, read, register::data_dir, ui::HyperWall};
use gpui::{prelude::*, *};
use std::time::{Duration, SystemTime};

/// Date de look.json et état du réglage « Suivre le thème ».
fn modified() -> (Option<SystemTime>, bool) {
    let look = read::look_path().and_then(|p| std::fs::metadata(p).ok()?.modified().ok());
    (look, data_dir().join("own-colors").exists())
}

pub fn run(theme_arg: Option<String>, lang_arg: Option<String>) {
    Application::new().with_assets(Assets).run(move |cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1180.), px(740.)), cx))),
            window_min_size: Some(size(px(980.), px(620.))),
            // La barre de titre est dessinée par HyperWall.
            titlebar: Some(TitlebarOptions {
                title: Some("HyperWall".into()),
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
            cx.new(|cx| {
                let theme = Theme::load(theme_arg.as_deref(), lang_arg.as_deref(), dark);
                cx.spawn(async move |this, cx| {
                    let mut last = modified();
                    loop {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        let now = modified();
                        if now != last {
                            last = now;
                            let theme = Theme::load(theme_arg.as_deref(), lang_arg.as_deref(), dark);
                            let alive = this.update(cx, |view: &mut HyperWall, cx| {
                                view.theme = theme;
                                cx.notify();
                            });
                            if alive.is_err() {
                                break;
                            }
                        }
                    }
                })
                .detach();
                HyperWall::new(theme, cx)
            })
        })
        .expect("impossible d'ouvrir la fenêtre");
        cx.activate(true);
    });
}
