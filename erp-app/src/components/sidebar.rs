use gpui::{Context, Div, div, prelude::*, px};

use crate::app::ErpApp;
use crate::components::button::{ButtonVariant, button};
use crate::components::logo::logo_mark;
use crate::routes::AuthenticatedRoute;

pub fn render_sidebar(app: &ErpApp, cx: &mut Context<ErpApp>) -> Div {
    let theme = app.theme();
    let collapsed = app.sidebar_collapsed;
    let width = if collapsed { px(68.0) } else { px(240.0) };

    let mut nav_items = div().flex().flex_col().gap(px(4.0));
    for route in AuthenticatedRoute::all() {
        let route_val = *route;
        let is_active = app.authenticated_route == route_val;
        let label = if collapsed {
            route_val.icon().to_string()
        } else {
            format!("{}  {}", route_val.icon(), route_val.label())
        };

        let item = div()
            .id(gpui::SharedString::from(format!(
                "nav-{}",
                route_val.label()
            )))
            .px(px(12.0))
            .py(px(9.0))
            .rounded_lg()
            .flex()
            .items_center()
            .justify_center()
            .when(!collapsed, |this| this.justify_start())
            .text_sm()
            .cursor_pointer()
            .bg(if is_active {
                theme.bg_active
            } else {
                gpui::transparent_black().into()
            })
            .text_color(if is_active {
                theme.accent
            } else {
                theme.text_secondary
            })
            .hover(move |s| {
                s.bg(if is_active {
                    theme.bg_active
                } else {
                    theme.bg_subtle
                })
                .text_color(if is_active {
                    theme.accent
                } else {
                    theme.text_primary
                })
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.navigate_authenticated(route_val, cx);
            }))
            .child(label);

        nav_items = nav_items.child(item);
    }

    let brand_header = div()
        .h(px(60.0))
        .px(px(16.0))
        .border_b_1()
        .border_color(theme.border)
        .flex()
        .items_center()
        .justify_center()
        .when(!collapsed, |this| this.justify_start())
        .gap(px(10.0))
        .child(logo_mark(30.0, theme))
        .when(!collapsed, |this| {
            this.child(
                div()
                    .text_lg()
                    .text_color(theme.accent)
                    .child("ERP"),
            )
        });

    let nav_section = div()
        .flex_1()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .when(!collapsed, |this| {
            this.child(
                div()
                    .px(px(12.0))
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child("NAVIGATION"),
            )
        })
        .child(nav_items);

    let sign_out_btn = button(
        "sidebar-sign-out",
        if collapsed { "↪" } else { "Sign Out" },
        ButtonVariant::DangerOutline,
        theme,
    )
    .w_full()
    .on_click(cx.listener(|this, _, _, cx| {
        this.sign_out(cx);
    }));

    let footer = div()
        .p(px(12.0))
        .border_t_1()
        .border_color(theme.border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(sign_out_btn)
        .when(!collapsed, |this| {
            this.child(
                div()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .flex()
                    .justify_center()
                    .child("ERP v0.1.0"),
            )
        });

    div()
        .w(width)
        .h_full()
        .flex_shrink_0()
        .bg(theme.bg_surface)
        .border_r_1()
        .border_color(theme.border)
        .flex()
        .flex_col()
        .child(brand_header)
        .child(nav_section)
        .child(footer)
}
