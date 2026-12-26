use gpui::{Context, Div, div, prelude::*, px};

use crate::app::ErpApp;
use crate::components::logo::logo_mark;
use crate::components::theme_toggle::theme_toggle;
use crate::routes::PublicRoute;
use crate::screens::{render_sign_in, render_sign_up};

pub fn render_public_layout(app: &ErpApp, cx: &mut Context<ErpApp>) -> Div {
    let theme = app.theme();

    let header = div()
        .w_full()
        .max_w(px(1120.0))
        .mx_auto()
        .px(px(24.0))
        .py(px(20.0))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(logo_mark(28.0, theme))
                .child(
                    div()
                        .text_xl()
                        .text_color(theme.text_primary)
                        .child("erp"),
                ),
        )
        .child(theme_toggle("public-theme-toggle", app, cx));

    let body = match app.public_route {
        PublicRoute::SignIn => render_sign_in(app, cx),
        PublicRoute::SignUp => render_sign_up(app, cx),
    };

    let footer = div()
        .w_full()
        .px(px(24.0))
        .py(px(20.0))
        .flex()
        .justify_center()
        .text_xs()
        .text_color(theme.text_muted)
        .child("ERP Desktop Shell — Powered by GPUI & Rust");

    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_between()
        .bg(theme.bg_canvas)
        .text_color(theme.text_primary)
        .child(header)
        .child(
            div()
                .flex_1()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(24.0))
                .child(div().w_full().max_w(px(440.0)).child(body)),
        )
        .child(footer)
}
