// Apparence : suit le look.json de rustyfiles (thème, accent, police, taille, langue, matière).
use crate::read;
use gpui::{rgba, Rgba};

#[derive(Clone)]
pub struct Theme {
    pub window: Rgba,
    pub card: Rgba,
    pub text: Rgba,
    pub text2: Rgba,
    pub border: Rgba,
    pub accent: Rgba,
    pub accent_text: Rgba,
    pub hover: Rgba,
    pub danger: Rgba,
    pub font: String,
    pub text_size: f32,
    pub blur: bool,
    pub french: bool,
}

impl Theme {
    pub fn t(&self, fr: &'static str, en: &'static str) -> &'static str {
        if self.french { fr } else { en }
    }

    pub fn load(theme_arg: Option<&str>, lang_arg: Option<&str>, system_dark: bool) -> Self {
        let look = read::look_json();
        let get = |k: &str| look.as_ref().and_then(|l| l.get(k)).and_then(|v| v.as_str()).map(str::to_string);
        let name = get("theme").or(theme_arg.map(str::to_string)).unwrap_or_default();
        let dark = match name.as_str() {
            "light" => false,
            "dark" | "black" => true,
            _ => system_dark,
        };
        let material = get("material").unwrap_or_else(|| "solid".into());
        let blur = name != "black" && material != "solid";
        let color = |key: &str, dark_default: u32, light_default: u32| {
            look.as_ref()
                .and_then(|l| l.get("colors")?.get(key)?.as_str())
                .and_then(parse)
                .unwrap_or_else(|| rgba(if dark { dark_default } else { light_default }))
        };
        let mut window = color("window", 0x202020ff, 0xf3f3f3ff);
        if !blur {
            window.a = 1.0;
        }
        if name == "black" && look.is_none() {
            window = rgba(0x000000ff);
        }
        let lang = get("language")
            .or(lang_arg.filter(|l| *l != "system").map(str::to_string))
            .unwrap_or_else(|| "fr".into());
        let percent = look.as_ref().and_then(|l| l.get("text_percent")?.as_f64()).unwrap_or(100.0);
        Theme {
            window,
            card: color("card", 0x2c2c2cff, 0xffffffff),
            text: color("text", 0xfffffff0, 0x000000e6),
            text2: color("text_secondary", 0xffffffb3, 0x00000099),
            border: color("border", 0xffffff14, 0x00000018),
            accent: color("accent", 0x4cc2ffff, 0x005fb8ff),
            accent_text: color("accent_text", 0x000000e6, 0xffffffff),
            hover: color("hover", 0xffffff0f, 0x0000000a),
            danger: color("danger", 0xff99a4ff, 0xc42b1cff),
            font: get("font").unwrap_or_else(|| "Segoe UI".into()),
            text_size: 14.0 * percent as f32 / 100.0,
            blur,
            french: lang.starts_with("fr"),
        }
    }
}

fn parse(hex: &str) -> Option<Rgba> {
    let h = hex.strip_prefix('#')?;
    let n = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(rgba((n << 8) | 0xff)),
        8 => Some(rgba(n)),
        _ => None,
    }
}
