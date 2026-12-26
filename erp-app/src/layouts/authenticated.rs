use gpui::{Context, Div, div, prelude::*, px};

use crate::app::ErpApp;
use crate::components::button::{ButtonVariant, button};
use crate::components::sidebar::render_sidebar;
use crate::components::theme_toggle::theme_toggle;
use crate::routes::AuthenticatedRoute;
use crate::screens::{render_dashboard, render_settings};

pub fn render_authenticated_layout(app: &ErpApp, cx: &mut Context<ErpApp>) -> Div {
    let theme = app.theme();
    let route = app.authenticated_route;

    let toggle_sidebar_btn = button(
        "sidebar-toggle",
        if app.sidebar_collapsed { "»" } else { "«" },
        ButtonVariant::Ghost,
        theme,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.toggle_sidebar(cx);
    }));

    let user_label = app
        .session
        .as_ref()
        .map(|s| s.email.clone())
        .unwrap_or_default();

    let header = div()
        .h(px(60.0))
        .flex_shrink_0()
        .px(px(20.0))
        .bg(theme.bg_surface)
        .border_b_1()
        .border_color(theme.border)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(toggle_sidebar_btn)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_base()
                                .text_color(theme.text_primary)
                                .child(route.label()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(route.description()),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(user_label),
                )
                .child(theme_toggle("auth-theme-toggle", app, cx)),
        );

    let screen_content = match route {
        AuthenticatedRoute::Dashboard => render_dashboard(app),
        AuthenticatedRoute::Settings => render_settings(app, cx),
    };

    let main_area = div()
        .flex_1()
        .h_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .bg(theme.bg_canvas)
        .child(header)
        .child(
            div()
                .id("main-scroll-area")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(px(24.0))
                .child(screen_content),
        );

    div()
        .size_full()
        .flex()
        .bg(theme.bg_canvas)
        .text_color(theme.text_primary)
        .child(render_sidebar(app, cx))
        .child(main_area)
}
