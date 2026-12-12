use crate::{comparison::ComboTag, theme};
use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

const TEXT_RATIO: f32 = 0.6;

pub fn tag_color(tag: ComboTag) -> u32 {
    theme::COMBO_COLORS[tag as usize]
}

pub fn tag_badge(tag: ComboTag, size: f32) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_sm()
        .bg(rgb(tag_color(tag)))
        .text_color(rgb(theme::ON_COMBO_COLOR))
        .text_size(px(size * TEXT_RATIO))
        .font_weight(FontWeight::BOLD)
        .child(tag.letter())
}
