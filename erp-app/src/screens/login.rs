use gpui::{Context, Div, div, prelude::*, px};

use crate::app::{ErpApp, SignUpStep};
use crate::components::button::{ButtonVariant, button};
use crate::components::card::{card, card_header};
use crate::routes::PublicRoute;
use crate::theme::Theme;

fn field_label(text: &'static str, theme: Theme) -> Div {
    div()
        .text_xs()
        .text_color(theme.text_secondary)
        .child(text)
}

fn alert_banner(message: String, is_error: bool, is_warning: bool, theme: Theme) -> Div {
    let (bg, border, fg) = if is_error {
        (theme.danger_soft, theme.danger_border, theme.danger)
    } else if is_warning {
        (theme.warning_soft, theme.warning, theme.warning)
    } else {
        (theme.success_soft, theme.success, theme.success)
    };

    div()
        .w_full()
        .p(px(12.0))
        .rounded_lg()
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_xs()
        .text_color(fg)
        .child(message)
}

pub fn render_sign_in(app: &ErpApp, cx: &mut Context<ErpApp>) -> Div {
    let theme = app.theme();
    let is_loading = app.auth_loading;

    let toggle_pw_btn = button(
        "signin-toggle-pw",
        if app.show_signin_password {
            "Hide"
        } else {
            "Show"
        },
        ButtonVariant::Ghost,
        theme,
    )
    .px(px(10.0))
    .on_click(cx.listener(|this, _, _, cx| {
        this.toggle_signin_password_visibility(cx);
    }));

    let submit_btn = button(
        "signin-submit-btn",
        if is_loading {
            "Signing in..."
        } else {
            "Sign in"
        },
        ButtonVariant::Primary,
        theme,
    )
    .w_full()
    .h(px(42.0))
    .when(is_loading, |this| this.opacity(0.65))
    .on_click(cx.listener(|this, _, _, cx| {
        this.submit_signin(cx);
    }));

    let to_signup_btn = button("goto-signup-btn", "Sign up", ButtonVariant::Ghost, theme)
        .px(px(6.0))
        .py(px(2.0))
        .text_color(theme.accent)
        .on_click(cx.listener(|this, _, _, cx| {
            this.navigate_public(PublicRoute::SignUp, cx);
        }));

    card(theme)
        .gap(px(16.0))
        .p(px(28.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_2xl()
                        .text_color(theme.text_primary)
                        .child("Welcome back"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_muted)
                        .child("Sign in to your account"),
                ),
        )
        .when(app.session_expired, |this| {
            this.child(alert_banner(
                "Your session has expired. Please sign in again.".to_string(),
                false,
                true,
                theme,
            ))
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(field_label("Email", theme))
                .child(app.signin_email.clone()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(field_label("Password", theme))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().min_w_0().child(app.signin_password.clone()))
                        .child(toggle_pw_btn),
                ),
        )
        .when_some(app.auth_error.clone(), |this, msg| {
            this.child(alert_banner(msg, true, false, theme))
        })
        .when_some(app.auth_notice.clone(), |this, msg| {
            this.child(alert_banner(msg, false, false, theme))
        })
        .child(submit_btn)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(2.0))
                .text_xs()
                .text_color(theme.text_muted)
                .child("Don't have an account?")
                .child(to_signup_btn),
        )
}

pub fn render_sign_up(app: &ErpApp, cx: &mut Context<ErpApp>) -> Div {
    let theme = app.theme();

    match &app.signup_step {
        SignUpStep::VerifyOtp { email } | SignUpStep::Verifying { email } => {
            let is_verifying = matches!(app.signup_step, SignUpStep::Verifying { .. });
            let display_email = email.clone();

            let verify_btn = button(
                "verify-email-btn",
                if is_verifying {
                    "Verifying..."
                } else {
                    "Verify Email"
                },
                ButtonVariant::Primary,
                theme,
            )
            .w_full()
            .h(px(42.0))
            .when(is_verifying, |this| this.opacity(0.65))
            .on_click(cx.listener(|this, _, _, cx| {
                this.submit_verify_email(cx);
            }));

            let back_btn = button(
                "back-to-signup-btn",
                "Back to Sign Up",
                ButtonVariant::Ghost,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.back_to_signup_form(cx);
            }));

            card(theme)
                .gap(px(16.0))
                .p(px(28.0))
                .child(card_header(
                    if is_verifying {
                        "Verifying Code..."
                    } else {
                        "Check Your Email"
                    },
                    format!("We sent a verification code to {display_email}"),
                    theme,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(field_label("6-digit verification code", theme))
                        .child(app.otp_input.clone()),
                )
                .when_some(app.auth_error.clone(), |this, msg| {
                    this.child(alert_banner(msg, true, false, theme))
                })
                .when_some(app.auth_notice.clone(), |this, msg| {
                    this.child(alert_banner(msg, false, false, theme))
                })
                .child(verify_btn)
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child("Didn't receive the code? Check your spam folder or try signing up again."),
                )
                .child(div().flex().justify_center().child(back_btn))
        }

        SignUpStep::Verified => {
            let to_signin_btn = button(
                "verified-signin-btn",
                "Proceed to Sign In",
                ButtonVariant::Primary,
                theme,
            )
            .w_full()
            .h(px(42.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.navigate_public(PublicRoute::SignIn, cx);
            }));

            card(theme)
                .gap(px(16.0))
                .p(px(28.0))
                .child(card_header(
                    "Email Verified!",
                    "Your account is ready. You can now sign in with your credentials.",
                    theme,
                ))
                .child(alert_banner(
                    "Account verified successfully.".to_string(),
                    false,
                    false,
                    theme,
                ))
                .child(to_signin_btn)
        }

        SignUpStep::Form | SignUpStep::Loading => {
            let is_loading = app.signup_step == SignUpStep::Loading;

            let toggle_pw_btn = button(
                "signup-toggle-pw",
                if app.show_signup_password {
                    "Hide"
                } else {
                    "Show"
                },
                ButtonVariant::Ghost,
                theme,
            )
            .px(px(10.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.toggle_signup_password_visibility(cx);
            }));

            let submit_btn = button(
                "signup-submit-btn",
                if is_loading {
                    "Creating account..."
                } else {
                    "Sign up"
                },
                ButtonVariant::Primary,
                theme,
            )
            .w_full()
            .h(px(42.0))
            .when(is_loading, |this| this.opacity(0.65))
            .on_click(cx.listener(|this, _, _, cx| {
                this.submit_signup(cx);
            }));

            let to_signin_btn = button("goto-signin-btn", "Sign in", ButtonVariant::Ghost, theme)
                .px(px(6.0))
                .py(px(2.0))
                .text_color(theme.accent)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.navigate_public(PublicRoute::SignIn, cx);
                }));

            card(theme)
                .gap(px(16.0))
                .p(px(28.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_2xl()
                                .text_color(theme.text_primary)
                                .child("Create an account"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.text_muted)
                                .child("Enter your details below to get started"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(field_label("Full Name", theme))
                        .child(app.signup_name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(field_label("Email", theme))
                        .child(app.signup_email.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(field_label("Password", theme))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(div().flex_1().min_w_0().child(app.signup_password.clone()))
                                .child(toggle_pw_btn),
                        ),
                )
                .when_some(app.auth_error.clone(), |this, msg| {
                    this.child(alert_banner(msg, true, false, theme))
                })
                .child(submit_btn)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(2.0))
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child("Already have an account?")
                        .child(to_signin_btn),
                )
        }
    }
}
