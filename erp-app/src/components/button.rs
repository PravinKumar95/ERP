use gpui::{ElementId, Stateful, div, prelude::*, px};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum ButtonVariant {
    Primary,
    Outline,
    Ghost,
    DangerOutline,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<String>,
    variant: ButtonVariant,
    theme: Theme,
) -> Stateful<gpui::Div> {
    let base = div()
        .id(id)
        .px(px(14.0))
        .py(px(8.0))
        .rounded_lg()
        .text_sm()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .cursor_pointer();

    let styled = match variant {
        ButtonVariant::Primary => base
            .bg(theme.accent)
            .text_color(gpui::white())
            .hover(move |s| s.bg(theme.accent_hover)),
        ButtonVariant::Outline => base
            .bg(theme.bg_surface)
            .border_1()
            .border_color(theme.border_strong)
            .text_color(theme.text_primary)
            .hover(move |s| s.bg(theme.bg_subtle)),
        ButtonVariant::Ghost => base
            .bg(gpui::transparent_black())
            .text_color(theme.text_secondary)
            .hover(move |s| s.bg(theme.bg_subtle).text_color(theme.text_primary)),
        ButtonVariant::DangerOutline => base
            .bg(theme.bg_surface)
            .border_1()
            .border_color(theme.danger_border)
            .text_color(theme.danger)
            .hover(move |s| s.bg(theme.danger_soft)),
    };

    styled.child(label.into())
}
