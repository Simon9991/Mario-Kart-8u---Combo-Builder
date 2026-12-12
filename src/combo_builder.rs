use gpui::{Context, Window, div, prelude::*, rgb};

const BACKGROUND_COLOR: u32 = 0x1b1d22;
const TEXT_COLOR: u32 = 0xf2f2f2;
const MUTED_TEXT_COLOR: u32 = 0x9aa0aa;

pub struct ComboBuilder;

impl Render for ComboBuilder {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .justify_center()
            .items_center()
            .bg(rgb(BACKGROUND_COLOR))
            .text_color(rgb(TEXT_COLOR))
            .child(div().text_2xl().child("MK8 Combo Builder"))
            .child(
                div()
                    .text_color(rgb(MUTED_TEXT_COLOR))
                    .child("Mario Kart 8 (Wii U) Time Trial combos"),
            )
    }
}
