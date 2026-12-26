use gpui::{Context, Entity, Render, Subscription, Window, prelude::*};

use crate::components::text_input::{TextInput, TextInputEvent};
use crate::layouts::{render_authenticated_layout, render_public_layout};
use crate::models::UserSession;
use crate::routes::{AuthenticatedRoute, PublicRoute};
use crate::services::auth::{self, StoredSession};
use crate::theme::{Theme, ThemeMode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignUpStep {
    Form,
    Loading,
    VerifyOtp { email: String },
    Verifying { email: String },
    Verified,
}

pub struct ErpApp {
    pub theme_mode: ThemeMode,
    pub session: Option<UserSession>,
    pub public_route: PublicRoute,
    pub authenticated_route: AuthenticatedRoute,
    pub sidebar_collapsed: bool,

    // Auth state
    pub auth_loading: bool,
    pub auth_error: Option<String>,
    pub auth_notice: Option<String>,
    pub session_expired: bool,
    pub signup_step: SignUpStep,
    pub show_signin_password: bool,
    pub show_signup_password: bool,

    // Text input entities
    pub signin_email: Entity<TextInput>,
    pub signin_password: Entity<TextInput>,
    pub signup_name: Entity<TextInput>,
    pub signup_email: Entity<TextInput>,
    pub signup_password: Entity<TextInput>,
    pub otp_input: Entity<TextInput>,

    _subscriptions: Vec<Subscription>,
}

impl ErpApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let theme_mode = ThemeMode::Light;
        let theme = Theme::from_mode(theme_mode);

        let signin_email = cx.new(|cx| TextInput::new("you@example.com", theme, cx));
        let signin_password =
            cx.new(|cx| TextInput::new("••••••••", theme, cx).with_masked(true));
        let signup_name = cx.new(|cx| TextInput::new("Jane Doe", theme, cx));
        let signup_email = cx.new(|cx| TextInput::new("you@example.com", theme, cx));
        let signup_password =
            cx.new(|cx| TextInput::new("••••••••", theme, cx).with_masked(true));
        let otp_input = cx.new(|cx| TextInput::new("Enter 6-digit code", theme, cx).with_max_len(6));

        let subscriptions = vec![
            cx.subscribe(&signin_email, |this, _, _: &TextInputEvent, cx| {
                this.submit_signin(cx);
            }),
            cx.subscribe(&signin_password, |this, _, _: &TextInputEvent, cx| {
                this.submit_signin(cx);
            }),
            cx.subscribe(&signup_name, |this, _, _: &TextInputEvent, cx| {
                this.submit_signup(cx);
            }),
            cx.subscribe(&signup_email, |this, _, _: &TextInputEvent, cx| {
                this.submit_signup(cx);
            }),
            cx.subscribe(&signup_password, |this, _, _: &TextInputEvent, cx| {
                this.submit_signup(cx);
            }),
            cx.subscribe(&otp_input, |this, _, _: &TextInputEvent, cx| {
                this.submit_verify_email(cx);
            }),
        ];

        let stored = auth::load_session();
        let session = stored.as_ref().map(|s| UserSession {
            email: s.email.clone(),
            token: s.token.clone(),
            session_cookies: s.session_cookies.clone(),
        });

        let mut app = Self {
            theme_mode,
            session,
            public_route: PublicRoute::SignIn,
            authenticated_route: AuthenticatedRoute::Dashboard,
            sidebar_collapsed: false,
            auth_loading: false,
            auth_error: None,
            auth_notice: None,
            session_expired: false,
            signup_step: SignUpStep::Form,
            show_signin_password: false,
            show_signup_password: false,
            signin_email,
            signin_password,
            signup_name,
            signup_email,
            signup_password,
            otp_input,
            _subscriptions: subscriptions,
        };

        // If a saved session exists and its JWT is expired, refresh it right away.
        if let Some(s) = stored
            && auth::is_jwt_expired(&s.token)
        {
            app.refresh_session(cx);
        }

        app.start_session_refresh_loop(cx);
        app
    }

    pub fn theme(&self) -> Theme {
        Theme::from_mode(self.theme_mode)
    }

    fn all_inputs(&self) -> [&Entity<TextInput>; 6] {
        [
            &self.signin_email,
            &self.signin_password,
            &self.signup_name,
            &self.signup_email,
            &self.signup_password,
            &self.otp_input,
        ]
    }

    fn sync_input_themes(&self, cx: &mut Context<Self>) {
        let theme = self.theme();
        for input in self.all_inputs() {
            input.update(cx, |i, cx| i.set_theme(theme, cx));
        }
    }

    fn set_signin_inputs_disabled(&self, disabled: bool, cx: &mut Context<Self>) {
        self.signin_email
            .update(cx, |i, cx| i.set_disabled(disabled, cx));
        self.signin_password
            .update(cx, |i, cx| i.set_disabled(disabled, cx));
    }

    fn set_signup_inputs_disabled(&self, disabled: bool, cx: &mut Context<Self>) {
        self.signup_name
            .update(cx, |i, cx| i.set_disabled(disabled, cx));
        self.signup_email
            .update(cx, |i, cx| i.set_disabled(disabled, cx));
        self.signup_password
            .update(cx, |i, cx| i.set_disabled(disabled, cx));
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.theme_mode = self.theme_mode.toggle();
        self.sync_input_themes(cx);
        cx.notify();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.theme_mode = mode;
        self.sync_input_themes(cx);
        cx.notify();
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    pub fn navigate_public(&mut self, route: PublicRoute, cx: &mut Context<Self>) {
        self.public_route = route;
        self.auth_error = None;
        self.auth_notice = None;
        if route == PublicRoute::SignUp {
            self.signup_step = SignUpStep::Form;
            self.set_signup_inputs_disabled(false, cx);
        }
        cx.notify();
    }

    pub fn navigate_authenticated(&mut self, route: AuthenticatedRoute, cx: &mut Context<Self>) {
        self.authenticated_route = route;
        cx.notify();
    }

    pub fn toggle_signin_password_visibility(&mut self, cx: &mut Context<Self>) {
        self.show_signin_password = !self.show_signin_password;
        let masked = !self.show_signin_password;
        self.signin_password
            .update(cx, |i, cx| i.set_masked(masked, cx));
        cx.notify();
    }

    pub fn toggle_signup_password_visibility(&mut self, cx: &mut Context<Self>) {
        self.show_signup_password = !self.show_signup_password;
        let masked = !self.show_signup_password;
        self.signup_password
            .update(cx, |i, cx| i.set_masked(masked, cx));
        cx.notify();
    }

    pub fn submit_signin(&mut self, cx: &mut Context<Self>) {
        if self.auth_loading {
            return;
        }
        let email = self.signin_email.read(cx).value().trim().to_string();
        let password = self.signin_password.read(cx).value();

        if email.is_empty() || password.is_empty() {
            self.auth_error = Some("Please enter both email and password.".to_string());
            cx.notify();
            return;
        }

        self.auth_loading = true;
        self.auth_error = None;
        self.auth_notice = None;
        self.set_signin_inputs_disabled(true, cx);
        cx.notify();

        #[cfg(not(target_family = "wasm"))]
        let task = cx
            .background_executor()
            .spawn(async move { auth::signin(email, password) });

        cx.spawn(async move |this, cx| {
            #[cfg(not(target_family = "wasm"))]
            let result = task.await;
            #[cfg(target_family = "wasm")]
            let result = auth::signin_async(email, password).await;

            this.update(cx, |app, cx| {
                app.auth_loading = false;
                app.set_signin_inputs_disabled(false, cx);
                match result {
                    Ok(resp) => {
                        auth::save_session(&StoredSession {
                            token: resp.token.clone(),
                            email: resp.email.clone(),
                            session_cookies: resp.session_cookies.clone(),
                        });
                        app.session = Some(UserSession {
                            email: resp.email,
                            token: resp.token,
                            session_cookies: resp.session_cookies,
                        });
                        app.session_expired = false;
                        app.auth_error = None;
                        app.signin_password.update(cx, |i, cx| i.clear(cx));
                        app.authenticated_route = AuthenticatedRoute::Dashboard;
                    }
                    Err(err) => {
                        app.auth_error = Some(err);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_signup(&mut self, cx: &mut Context<Self>) {
        if matches!(self.signup_step, SignUpStep::Loading | SignUpStep::Verifying { .. }) {
            return;
        }

        let name = self.signup_name.read(cx).value().trim().to_string();
        let email = self.signup_email.read(cx).value().trim().to_string();
        let password = self.signup_password.read(cx).value();

        if name.is_empty() || email.is_empty() || password.is_empty() {
            self.auth_error = Some("Please fill in your name, email, and password.".to_string());
            cx.notify();
            return;
        }

        self.auth_error = None;
        self.auth_notice = None;
        self.signup_step = SignUpStep::Loading;
        self.set_signup_inputs_disabled(true, cx);
        cx.notify();

        let submitted_email = email.clone();
        #[cfg(not(target_family = "wasm"))]
        let task = cx
            .background_executor()
            .spawn(async move { auth::signup(name, email, password) });

        cx.spawn(async move |this, cx| {
            #[cfg(not(target_family = "wasm"))]
            let result = task.await;
            #[cfg(target_family = "wasm")]
            let result = auth::signup_async(name, email, password).await;

            this.update(cx, |app, cx| {
                app.set_signup_inputs_disabled(false, cx);
                match result {
                    Ok(()) => {
                        app.otp_input.update(cx, |i, cx| i.clear(cx));
                        app.otp_input.update(cx, |i, cx| i.set_disabled(false, cx));
                        app.signup_step = SignUpStep::VerifyOtp {
                            email: submitted_email,
                        };
                        app.auth_notice =
                            Some("Verification code sent to your email.".to_string());
                    }
                    Err(err) => {
                        app.auth_error = Some(err);
                        app.signup_step = SignUpStep::Form;
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn submit_verify_email(&mut self, cx: &mut Context<Self>) {
        let email = match &self.signup_step {
            SignUpStep::VerifyOtp { email } => email.clone(),
            _ => return,
        };

        let otp = self.otp_input.read(cx).value().trim().to_string();
        if otp.is_empty() {
            self.auth_error = Some("Please enter the verification code.".to_string());
            cx.notify();
            return;
        }

        self.auth_error = None;
        self.auth_notice = None;
        self.signup_step = SignUpStep::Verifying {
            email: email.clone(),
        };
        self.otp_input.update(cx, |i, cx| i.set_disabled(true, cx));
        cx.notify();

        let task_email = email.clone();
        #[cfg(not(target_family = "wasm"))]
        let task = cx
            .background_executor()
            .spawn(async move { auth::verify_email(task_email, otp) });

        cx.spawn(async move |this, cx| {
            #[cfg(not(target_family = "wasm"))]
            let result = task.await;
            #[cfg(target_family = "wasm")]
            let result = auth::verify_email_async(task_email, otp).await;

            this.update(cx, |app, cx| {
                app.otp_input.update(cx, |i, cx| i.set_disabled(false, cx));
                match result {
                    Ok(()) => {
                        app.signup_step = SignUpStep::Verified;
                        app.auth_notice = Some(
                            "Email verified successfully! You can now sign in.".to_string(),
                        );
                    }
                    Err(err) => {
                        app.auth_error = Some(err);
                        app.signup_step = SignUpStep::VerifyOtp { email };
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn back_to_signup_form(&mut self, cx: &mut Context<Self>) {
        self.signup_step = SignUpStep::Form;
        self.auth_error = None;
        self.auth_notice = None;
        self.set_signup_inputs_disabled(false, cx);
        self.otp_input.update(cx, |i, cx| i.clear(cx));
        cx.notify();
    }

    pub fn refresh_session(&mut self, cx: &mut Context<Self>) {
        let Some(cookies) = self
            .session
            .as_ref()
            .and_then(|s| s.session_cookies.clone())
            .filter(|c| !c.is_empty())
        else {
            self.expire_session(cx);
            return;
        };

        #[cfg(not(target_family = "wasm"))]
        let task = cx
            .background_executor()
            .spawn(async move { auth::refresh_token(cookies) });

        cx.spawn(async move |this, cx| {
            #[cfg(not(target_family = "wasm"))]
            let result = task.await;
            #[cfg(target_family = "wasm")]
            let result = auth::refresh_token_async(cookies).await;

            this.update(cx, |app, cx| {
                match result {
                    Ok(refreshed) => {
                        auth::save_session(&refreshed);
                        app.session = Some(UserSession {
                            email: refreshed.email,
                            token: refreshed.token,
                            session_cookies: refreshed.session_cookies,
                        });
                    }
                    Err(_) => {
                        app.expire_session(cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn start_session_refresh_loop(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(30))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        if let Some(session) = &app.session
                            && auth::is_jwt_expired(&session.token)
                        {
                            app.refresh_session(cx);
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn expire_session(&mut self, cx: &mut Context<Self>) {
        auth::clear_session();
        self.session = None;
        self.session_expired = true;
        self.public_route = PublicRoute::SignIn;
        self.auth_error = None;
        self.auth_notice = None;
        cx.notify();
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        auth::clear_session();
        self.session = None;
        self.session_expired = false;
        self.auth_error = None;
        self.auth_notice = None;
        self.signup_step = SignUpStep::Form;
        self.public_route = PublicRoute::SignIn;
        self.authenticated_route = AuthenticatedRoute::Dashboard;
        for input in self.all_inputs() {
            input.update(cx, |i, cx| {
                i.set_disabled(false, cx);
                i.clear(cx);
            });
        }
        cx.notify();
    }
}

impl Render for ErpApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.session.is_some() {
            render_authenticated_layout(self, cx).into_any_element()
        } else {
            render_public_layout(self, cx).into_any_element()
        }
    }
}
