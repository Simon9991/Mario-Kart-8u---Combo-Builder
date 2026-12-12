#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod combo_builder;
#[expect(
    dead_code,
    reason = "the combo builder UI does not read the game data yet"
)]
mod data;

use combo_builder::ComboBuilder;
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

const WINDOW_TITLE: &str = "MK8 Combo Builder";
const WINDOW_WIDTH: f32 = 1100.0;
const WINDOW_HEIGHT: f32 = 720.0;

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(WINDOW_TITLE.into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let opening = cx.open_window(options, |_window, cx| cx.new(|_cx| ComboBuilder));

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
