use gpui::{Div, div, prelude::*, px};

use crate::theme::Theme;

pub fn logo_mark(size_px: f32, theme: Theme) -> Div {
    div()
        .size(px(size_px))
        .rounded_lg()
        .bg(theme.accent)
        .text_color(gpui::white())
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .child("E")
}
