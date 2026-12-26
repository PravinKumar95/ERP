use gpui::{Div, Hsla, div, prelude::*, px};

use crate::theme::Theme;

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum BadgeTone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

pub fn badge(label: impl Into<String>, tone: BadgeTone, theme: Theme) -> Div {
    let (bg, fg): (Hsla, Hsla) = match tone {
        BadgeTone::Neutral => (theme.bg_subtle, theme.text_secondary),
        BadgeTone::Accent => (theme.accent_soft, theme.accent),
        BadgeTone::Success => (theme.success_soft, theme.success),
        BadgeTone::Warning => (theme.warning_soft, theme.warning),
        BadgeTone::Danger => (theme.danger_soft, theme.danger),
    };

    div()
        .px(px(8.0))
        .py(px(3.0))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .child(label.into())
}
