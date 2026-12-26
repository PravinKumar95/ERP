use dioxus::prelude::*;

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::empty_state::EmptyState;
use crate::i18n::tr;

#[component]
pub fn Dashboard() -> Element {
    let title = tr("dashboard");
    let auth = crate::services::use_auth();
    let user_email = auth.auth_email.read().clone().unwrap_or_default();

    rsx! {
        div { class: "flex flex-col h-full w-full min-h-0",
            div { class: "shrink-0 p-3 md:p-6 pb-2 md:pb-3 border-b border-stone-200/60 dark:border-stone-800 bg-white dark:bg-stone-900 flex items-center justify-between gap-4",
                div { class: "flex flex-col gap-1 min-w-0",
                    h1 { class: "text-lg md:text-2xl font-bold tracking-tight text-gray-900 dark:text-gray-100 truncate", "📊 {title}" }
                    p { class: "hidden sm:block text-xs md:text-sm text-gray-500 dark:text-gray-400",
                        if user_email.is_empty() {
                            "Overview and workspace status"
                        } else {
                            "Signed in as {user_email}"
                        }
                    }
                }
                Badge { variant: BadgeVariant::Secondary, "Auth Ready" }
            }

            div { class: "flex-1 overflow-y-auto min-h-0 p-3 md:p-6",
                div { class: "flex flex-col gap-4 md:gap-6 w-full max-w-6xl mx-auto pb-16 md:pb-20",
                    div { class: "grid gap-4 sm:grid-cols-2 lg:grid-cols-4",
                        Card {
                            CardHeader { class: "pb-2",
                                CardDescription { "Backend Stack" }
                                CardTitle { class: "text-xl font-bold", "Axum + SQLx" }
                            }
                            CardContent { class: "text-xs text-gray-500 dark:text-gray-400", "Lambda HTTP ready" }
                        }
                        Card {
                            CardHeader { class: "pb-2",
                                CardDescription { "Frontend Stack" }
                                CardTitle { class: "text-xl font-bold", "Dioxus 0.7" }
                            }
                            CardContent { class: "text-xs text-gray-500 dark:text-gray-400", "Rust WASM + Tailwind" }
                        }
                        Card {
                            CardHeader { class: "pb-2",
                                CardDescription { "Auth Endpoints" }
                                CardTitle { class: "text-xl font-bold", "4 Routes" }
                            }
                            CardContent { class: "text-xs text-gray-500 dark:text-gray-400", "Sign in, sign up, OTP, refresh" }
                        }
                        Card {
                            CardHeader { class: "pb-2",
                                CardDescription { "Database" }
                                CardTitle { class: "text-xl font-bold", "PostgreSQL" }
                            }
                            CardContent { class: "text-xs text-gray-500 dark:text-gray-400", "Neon + SQLx migrations" }
                        }
                    }

                    EmptyState {
                        icon: "📦",
                        title: "No domain modules yet",
                        description: "Add routes in erp-backend/src/api and corresponding screens in erp-app/src/screens.",
                    }
                }
            }
        }
    }
}
