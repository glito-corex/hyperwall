use crate::layout::Theme;
use gpui::{prelude::*, *};

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, theme: &Theme, primary: bool) -> Stateful<Div> {
    let (bg, fg) = if primary { (theme.accent, theme.accent_text) } else { (theme.card, theme.text) };
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
        .child(label.into())
}
