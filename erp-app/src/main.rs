// Initial deployment trigger.
#![cfg_attr(target_family = "wasm", no_main)]

mod app;
mod components;
mod layouts;
mod models;
mod routes;
mod screens;
mod services;
mod theme;

use app::ErpApp;
use components::text_input::bind_text_input_keys;
use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
#[cfg(not(target_family = "wasm"))]
use gpui::{KeyBinding, actions};

#[cfg(not(target_family = "wasm"))]
use gpui_platform::application;
#[cfg(target_family = "wasm")]
use gpui_platform::single_threaded_web as application;

#[cfg(not(target_family = "wasm"))]
actions!(erp_app, [Quit]);

#[cfg(target_family = "wasm")]
fn load_web_fonts(cx: &App) {
    use std::borrow::Cow;

    let fonts = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans-Bold.ttf").as_slice()),
    ];
    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to load bundled Noto Sans fonts");
}

fn run_app() {
    application().run(|cx: &mut App| {
        #[cfg(target_family = "wasm")]
        load_web_fonts(cx);

        bind_text_input_keys(cx);
        #[cfg(not(target_family = "wasm"))]
        {
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        }

        let bounds = Bounds::centered(None, size(px(1200.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(720.0), px(480.0))),
                ..Default::default()
            },
            |_, cx| cx.new(ErpApp::new),
        )
        .expect("failed to open ERP window");
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run_app();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run_app();
}
