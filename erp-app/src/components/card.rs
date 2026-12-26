use gpui::{Div, div, prelude::*, px};

use crate::theme::Theme;

pub fn card(theme: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .rounded_xl()
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border)
}

pub fn card_header(title: impl Into<String>, description: impl Into<String>, theme: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_base()
                .text_color(theme.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_muted)
                .child(description.into()),
        )
}
