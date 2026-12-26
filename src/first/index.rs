// Ouvre la fenêtre et suit les changements de look.json.
use crate::{layout::Theme, read, ui::HyperWall};
use gpui::{prelude::*, *};
use std::time::Duration;

fn modified() -> Option<std::time::SystemTime> {
    std::fs::metadata(read::look_path()?).ok()?.modified().ok()
}

pub fn run(theme_arg: Option<String>, lang_arg: Option<String>) {
    Application::new().run(move |cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(880.), px(600.)), cx))),
            titlebar: Some(TitlebarOptions { title: Some("HyperWall".into()), ..Default::default() }),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
            cx.new(|cx| {
                let theme = Theme::load(theme_arg.as_deref(), lang_arg.as_deref(), dark);
                // Une lecture de date toutes les 2 s : coût négligeable.
                cx.spawn(async move |this, cx| {
                    let mut last = modified();
                    loop {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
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
                HyperWall::new(theme)
            })
        })
        .expect("impossible d'ouvrir la fenêtre");
        cx.activate(true);
    });
}
