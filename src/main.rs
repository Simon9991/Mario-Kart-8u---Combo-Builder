#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod coins;
mod combo;
mod combo_builder;
mod comparison;
mod data;
mod theme;

use combo_builder::{ComboBuilder, FocusNext, FocusPrevious};
use gpui::{
    App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;
use image::{ImageFormat, RgbaImage};
use std::sync::Arc;

const APP_ID: &str = "io.github.simon9991.combo-builder-mk8";
const WINDOW_TITLE: &str = "MK8 Combo Builder";
const WINDOW_ICON: &[u8] = include_bytes!("../assets/icon.png");
const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 880.0;
const WINDOW_MIN_WIDTH: f32 = 960.0;
const WINDOW_MIN_HEIGHT: f32 = 600.0;

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(WINDOW_MIN_WIDTH), px(WINDOW_MIN_HEIGHT))),
            app_id: Some(APP_ID.into()),
            icon: window_icon(),
            titlebar: Some(TitlebarOptions {
                title: Some(WINDOW_TITLE.into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let opening = cx.open_window(options, |window, cx| {
            cx.new(|cx| ComboBuilder::new(window, cx))
        });

        cx.bind_keys([
            KeyBinding::new("tab", FocusNext, None),
            KeyBinding::new("shift-tab", FocusPrevious, None),
        ]);
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        cx.spawn(async move |cx| {
            if let Err(err) = opening.await {
                eprintln!("failed to open the main window: {err:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();

        cx.activate(true);
    });
}

// only X11 reads the icon from the window: macOS takes it from the app bundle,
// Windows from the executable and Wayland from the desktop entry matching the app id
fn window_icon() -> Option<Arc<RgbaImage>> {
    match image::load_from_memory_with_format(WINDOW_ICON, ImageFormat::Png) {
        Ok(icon) => Some(Arc::new(icon.into_rgba8())),
        Err(err) => {
            eprintln!("failed to decode the window icon: {err}");
            None
        }
    }
}
