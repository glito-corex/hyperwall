// Apparence : suit rustyfiles (look.json) par défaut ; sinon les couleurs des maquettes HyperWall.
use crate::{read, register::data_dir};
use gpui::{rgba, Rgba};

#[derive(Clone)]
pub struct Theme {
    pub window: Rgba,
    pub panel: Rgba,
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
    pub follow: bool,
}

/// Réglage « Suivre le thème de rustyfiles » (activé tant que le fichier n'existe pas).
pub fn set_follow(follow: bool) {
    let file = data_dir().join("own-colors");
    if follow {
        let _ = std::fs::remove_file(file);
    } else {
        let _ = std::fs::create_dir_all(data_dir());
        let _ = std::fs::write(file, "1");
    }
}

impl Theme {
    pub fn t(&self, fr: &'static str, en: &'static str) -> &'static str {
        if self.french { fr } else { en }
    }

    pub fn load(theme_arg: Option<&str>, lang_arg: Option<&str>, system_dark: bool) -> Self {
        let follow = !data_dir().join("own-colors").exists();
        let file = read::look_json();
        let get = |k: &str| file.as_ref().and_then(|l| l.get(k)).and_then(|v| v.as_str()).map(str::to_string);
        // Les couleurs de rustyfiles ne servent que si le réglage est activé.
        let look = file.as_ref().filter(|_| follow);
        let name = if follow { get("theme").or(theme_arg.map(str::to_string)).unwrap_or_default() } else { String::new() };
        let dark = match name.as_str() {
            "light" => false,
            "system" => system_dark,
            _ => true,
        };
        let material = if follow { get("material").unwrap_or_else(|| "solid".into()) } else { "solid".into() };
        let blur = name != "black" && material != "solid";
        let color = |key: &str, dark_default: u32, light_default: u32| {
            look.and_then(|l| l.get("colors")?.get(key)?.as_str())
                .and_then(parse)
                .unwrap_or_else(|| rgba(if dark { dark_default } else { light_default }))
        };
        let mut window = color("window", 0x15171dff, 0xf3f3f3ff);
        if !blur {
            window.a = 1.0;
        }
        let lang = get("language")
            .or(lang_arg.filter(|l| *l != "system").map(str::to_string))
            .unwrap_or_else(|| "fr".into());
        let percent = file.as_ref().and_then(|l| l.get("text_percent")?.as_f64()).unwrap_or(100.0);
        Theme {
            window,
            panel: color("side", 0x1a1d24ff, 0xeaeaeaff),
            card: color("card", 0x22262eff, 0xffffffff),
            text: color("text", 0xf4f5f7ff, 0x000000e6),
            text2: color("text_secondary", 0x9aa0abff, 0x00000099),
            border: color("border", 0x323741ff, 0x00000022),
            accent: color("accent", 0xff2d46ff, 0xd81f37ff),
            accent_text: color("accent_text", 0xffffffff, 0xffffffff),
            hover: color("hover", 0xffffff12, 0x0000000c),
            danger: color("danger", 0xff8a96ff, 0xc42b1cff),
            font: get("font").unwrap_or_else(|| "Segoe UI".into()),
            text_size: 14.0 * percent as f32 / 100.0,
            blur,
            french: lang.starts_with("fr"),
            follow,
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
