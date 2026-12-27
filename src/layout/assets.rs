// Logo et pictogrammes intégrés à l'exe (aucun fichier à côté).
use gpui::{prelude::*, *};
use std::{borrow::Cow, sync::Arc};

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let d = match path {
            "search" => "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5",
            "refresh" => "M20 11a8 8 0 0 0-14-4L4 9M4 4v5h5M4 13a8 8 0 0 0 14 4l2-2M20 20v-5h-5",
            "star" => "M12 3l2.8 5.8 6.2.9-4.5 4.4 1 6.2-5.500-2.900-5.500 2.900 1-6.2L3 9.700l6.2-.9z",
            "check" => "M5 12l5 5 9-10",
            "monitor" => "M3 4h18v12H3zM8 21h8M12 16v5",
            "folder" => "M3 6h6l2 2h10v11H3z",
            "file" => "M6 3h8l5 5v13H6zM14 3v5h5",
            "tag" => "M3 3h8l10 10-8 8L3 11zM7.5 7.5h.1",
            "building" => "M5 21V5l7-2v18M12 9h7v12M3 21h18M8 8h1M8 12h1M8 16h1M15 13h1M15 17h1",
            "link" => "M9 15l6-6M11 6l2-2a4.200 4.200 0 0 1 6 6l-2 2M13 18l-2 2a4.200 4.200 0 0 1-6-6l2-2",
            "mail" => "M3 5h18v14H3zM3 6l9 7 9-7",
            "image" => "M3 4h18v16H3zM3 17l5-5 4 4 3-3 6 6M15.500 8.500h.1",
            "grid" => "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z",
            "copy" => "M9 9h11v11H9zM15 5V4H4v11h1",
            "keyboard" => "M2 6h20v12H2zM6 10h.1M10 10h.1M14 10h.1M18 10h.1M7 14h10",
            "plus" => "M12 5v14M5 12h14",
            "min" => "M5 12h14",
            "max" => "M6 6h12v12H6z",
            "close" => "M6 6l12 12M18 6L6 18",
            _ => return Ok(None),
        };
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>"#
        );
        Ok(Some(Cow::Owned(svg.into_bytes())))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

pub fn icon(name: &'static str, size: f32, color: Rgba) -> Svg {
    svg().path(name).w(px(size)).h(px(size)).flex_none().text_color(color)
}

pub fn logo_image() -> Arc<Image> {
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/logo.png"));
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}
