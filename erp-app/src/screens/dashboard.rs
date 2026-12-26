use gpui::{Div, div, prelude::*, px};

use crate::app::ErpApp;
use crate::components::badge::{BadgeTone, badge};
use crate::components::card::card;
use crate::components::empty_state::empty_state;
use crate::models::MetricCardData;

pub fn render_dashboard(app: &ErpApp) -> Div {
    let theme = app.theme();

    let metrics = [
        MetricCardData {
            title: "Backend Stack",
            value: "Axum + SQLx",
            subtitle: "Lambda HTTP ready",
        },
        MetricCardData {
            title: "Frontend Stack",
            value: "GPUI 0.3.6",
            subtitle: "Native desktop UI",
        },
        MetricCardData {
            title: "API Status",
            value: "Auth Ready",
            subtitle: "4 auth routes enabled",
        },
        MetricCardData {
            title: "Database",
            value: "PostgreSQL",
            subtitle: "Migrations scaffolded",
        },
    ];

    let mut grid = div().flex().flex_wrap().gap(px(16.0));
    for item in metrics {
        let metric_card = card(theme)
            .flex_1()
            .min_w(px(200.0))
            .gap(px(8.0))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(item.title),
            )
            .child(
                div()
                    .text_2xl()
                    .text_color(theme.text_primary)
                    .child(item.value),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child(item.subtitle),
            );
        grid = grid.child(metric_card);
    }

    div()
        .w_full()
        .max_w(px(1120.0))
        .mx_auto()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_xl()
                                .text_color(theme.text_primary)
                                .child("Welcome to ERP"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.text_muted)
                                .child("Workspace scaffold mirroring farmiz architecture."),
                        ),
                )
                .child(badge("Auth Live", BadgeTone::Success, theme)),
        )
        .child(grid)
        .child(empty_state(
            "▦",
            "No domain modules yet",
            "Add routes in erp-backend/src/api and corresponding screens in erp-app/src/screens.",
            theme,
        ))
}
