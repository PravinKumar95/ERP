use gpui::{Context, Div, div, prelude::*, px};

use crate::app::ErpApp;
use crate::components::badge::{BadgeTone, badge};
use crate::components::button::{ButtonVariant, button};
use crate::components::card::{card, card_header};
use crate::theme::ThemeMode;

pub fn render_settings(app: &ErpApp, cx: &mut Context<ErpApp>) -> Div {
    let theme = app.theme();

    let light_variant = if app.theme_mode == ThemeMode::Light {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Outline
    };
    let dark_variant = if app.theme_mode == ThemeMode::Dark {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Outline
    };

    let light_btn = button("theme-light-btn", "Light", light_variant, theme).on_click(
        cx.listener(|this, _, _, cx| {
            this.set_theme_mode(ThemeMode::Light, cx);
        }),
    );

    let dark_btn = button("theme-dark-btn", "Dark", dark_variant, theme).on_click(
        cx.listener(|this, _, _, cx| {
            this.set_theme_mode(ThemeMode::Dark, cx);
        }),
    );

    let info_item = |label: &'static str, value: &'static str| {
        div()
            .flex_1()
            .min_w(px(180.0))
            .p(px(14.0))
            .rounded_lg()
            .bg(theme.bg_subtle)
            .border_1()
            .border_color(theme.border)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(div().text_xs().text_color(theme.text_muted).child(label))
            .child(div().text_sm().text_color(theme.text_primary).child(value))
    };

    div()
        .w_full()
        .max_w(px(1120.0))
        .mx_auto()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            card(theme)
                .child(card_header(
                    "Appearance & Theme",
                    "Switch between light and dark color themes.",
                    theme,
                ))
                .child(
                    div()
                        .p(px(14.0))
                        .rounded_lg()
                        .bg(theme.bg_subtle)
                        .border_1()
                        .border_color(theme.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(theme.text_primary)
                                        .child(format!("Current theme: {}", app.theme_mode.label())),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_muted)
                                        .child("Applies immediately across all screens"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(light_btn)
                                .child(dark_btn),
                        ),
                ),
        )
        .child(
            card(theme)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(card_header(
                            "About ERP App",
                            "System metadata and stack information.",
                            theme,
                        ))
                        .child(badge("Offline", BadgeTone::Neutral, theme)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(12.0))
                        .child(info_item("Version", "v0.1.0"))
                        .child(info_item("Frontend Engine", "GPUI (Rust Native)"))
                        .child(info_item("Backend Stack", "Axum + Lambda HTTP + SQLx")),
                ),
        )
}
