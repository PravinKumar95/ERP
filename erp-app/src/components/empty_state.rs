use gpui::{Div, div, prelude::*, px};

use crate::theme::Theme;

pub fn empty_state(
    icon: impl Into<String>,
    title: impl Into<String>,
    description: impl Into<String>,
    theme: Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .py(px(44.0))
        .px(px(24.0))
        .rounded_xl()
        .bg(theme.bg_surface)
        .border_1()
        .border_dashed()
        .border_color(theme.border_strong)
        .child(
            div()
                .size(px(44.0))
                .rounded_full()
                .bg(theme.accent_soft)
                .text_color(theme.accent)
                .flex()
                .items_center()
                .justify_center()
                .text_lg()
                .child(icon.into()),
        )
        .child(
            div()
                .text_base()
                .text_color(theme.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.text_muted)
                .child(description.into()),
        )
}
