use gpui::{Context, ElementId, Stateful, prelude::*};

use crate::app::ErpApp;
use crate::components::button::{ButtonVariant, button};
use crate::theme::ThemeMode;

pub fn theme_toggle(
    id: impl Into<ElementId>,
    app: &ErpApp,
    cx: &mut Context<ErpApp>,
) -> Stateful<gpui::Div> {
    let theme = app.theme();
    let label = match app.theme_mode {
        ThemeMode::Light => "Dark Mode",
        ThemeMode::Dark => "Light Mode",
    };

    button(id, label, ButtonVariant::Outline, theme).on_click(cx.listener(|this, _, _, cx| {
        this.toggle_theme(cx);
    }))
}
