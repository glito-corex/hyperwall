use crate::{assets::icon, layout::Theme};
use gpui::{prelude::*, *};

fn base(id: impl Into<ElementId>, theme: &Theme, primary: bool) -> Stateful<Div> {
    let (bg, fg) = if primary { (theme.accent, theme.accent_text) } else { (theme.card, theme.text) };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(if primary { theme.accent } else { theme.border })
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, theme: &Theme, primary: bool) -> Stateful<Div> {
    base(id, theme, primary).child(label.into())
}

/// Bouton avec un pictogramme devant le texte.
pub fn icon_button(
    id: impl Into<ElementId>,
    name: &'static str,
    label: impl Into<SharedString>,
    theme: &Theme,
    primary: bool,
) -> Stateful<Div> {
    let color = if primary { theme.accent_text } else { theme.text };
    base(id, theme, primary).child(icon(name, 16., color)).child(label.into())
}
