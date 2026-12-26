// Onglet Fond d'écran.
use crate::{background, button::button, card::card, ui::HyperWall};
use gpui::{prelude::*, *};
use std::sync::Arc;

pub fn view(view: &HyperWall, cx: &mut Context<HyperWall>) -> Div {
    let t = &view.theme;

    let mut styles = div().flex().flex_wrap().gap_2();
    for (i, (fr, en, _, _)) in background::STYLES.into_iter().enumerate() {
        styles = styles.child(button(("style", i), t.t(fr, en), t, view.style == i).on_click(cx.listener(
            move |this, _, _, cx| {
                this.style = i;
                cx.notify();
            },
        )));
    }

    let choose = button("choose", t.t("Choisir une image…", "Choose a picture…"), t, false).on_click(cx.listener(
        |this, _, _, cx| {
            this.task(
                cx,
                || {
                    let path = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"])
                        .pick_file()?;
                    let thumb = background::thumbnail(&path);
                    Some((path, thumb))
                },
                |v, picked| {
                    let Some((path, thumb)) = picked else { return };
                    match thumb {
                        Ok(bytes) => {
                            v.preview = Some(Arc::new(Image::from_bytes(ImageFormat::Png, bytes)));
                            v.image = Some(path);
                            v.status = None;
                        }
                        Err(e) => v.status = Some((e, true)),
                    }
                },
            );
        },
    ));

    let apply = button("apply", t.t("Appliquer", "Apply"), t, true).on_click(cx.listener(|this, _, _, cx| {
        let Some(path) = this.image.clone() else { return };
        let (style, msg) = (this.style, this.theme.t("Fond d'écran changé.", "Wallpaper changed."));
        this.task(cx, move || background::apply(&path, style), move |v, r| v.report(r, msg));
    }));

    let restore = button("restore-wall", t.t("Restaurer l'ancien", "Restore previous"), t, false).on_click(
        cx.listener(|this, _, _, cx| {
            let msg = this.theme.t("Ancien fond d'écran remis.", "Previous wallpaper restored.");
            this.task(cx, background::restore, move |v, r| v.report(r, msg));
        }),
    );

    let mut preview = card(t).items_center();
    preview = match &view.preview {
        Some(image) => preview.child(img(image.clone()).w(px(480.)).h(px(270.)).object_fit(ObjectFit::Contain)),
        None => preview.child(div().text_color(t.text2).child(t.t(
            "Aucune image choisie (PNG, JPG, BMP, GIF, TIFF, WebP, jusqu'en 8K).",
            "No picture chosen (PNG, JPG, BMP, GIF, TIFF, WebP, up to 8K).",
        ))),
    };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(preview)
        .child(styles)
        .child(div().flex().gap_2().child(choose).child(apply).child(restore))
        .when(view.busy, |d| d.child(t.t("Un instant…", "One moment…")))
}
