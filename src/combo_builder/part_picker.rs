use super::{
    ComboBuilder,
    tag_badge::{tag_badge, tag_color},
};
use crate::{comparison::ComboTag, data::Slot, theme};
use gpui::{Context, Div, FontWeight, Role, Stateful, div, prelude::*, px, rgb, transparent_black};

const HEADER_TEXT_SIZE: f32 = 11.0;
const GROUP_GAP: f32 = 6.0;
const GROUP_PADDING: f32 = 3.0;
const CHIP_PADDING_Y: f32 = 2.0;
const HINT_BADGE_SIZE: f32 = 16.0;
const MARKER_SIZE: f32 = 14.0;
const ACTIVE_GROUP_BORDER_OPACITY: f32 = 0.5;

impl ComboBuilder {
    pub(super) fn render_editing_hint(&self) -> Option<Div> {
        let tag = self.comparison.active().tag;

        if self.comparison.is_single() {
            return None;
        }

        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(rgb(theme::TEXT_MUTED))
                .child(tag_badge(tag, HINT_BADGE_SIZE))
                .child(format!(
                    "Editing combo {}. Letters mark the parts used by the other combos.",
                    tag.letter()
                )),
        )
    }

    pub(super) fn render_picker(&self, slot: Slot, cx: &mut Context<Self>) -> Stateful<Div> {
        let groups = &self.stat_groups[slot as usize];
        let active = self.comparison.active();

        div()
            .id(("picker", slot as usize))
            .role(Role::RadioGroup)
            .aria_label(slot.name())
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(HEADER_TEXT_SIZE))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(slot.name().to_uppercase()),
                    )
                    .child(
                        div()
                            .text_color(rgb(tag_color(active.tag)))
                            .child(active.combo.part(slot).name),
                    ),
            )
            .child(
                div().flex().flex_wrap().gap(px(GROUP_GAP)).children(
                    groups
                        .iter()
                        .map(|group| self.render_group(slot, group, cx)),
                ),
            )
    }

    fn render_group(&self, slot: Slot, group: &[usize], cx: &mut Context<Self>) -> Div {
        let active = self.comparison.active();
        let is_active = group
            .iter()
            .any(|index| active.combo.is_selected(slot, *index));

        div()
            .flex()
            .flex_wrap()
            .gap_1()
            .p(px(GROUP_PADDING))
            .rounded_md()
            .border_1()
            .border_color(rgb(theme::BORDER))
            .bg(rgb(theme::SURFACE))
            .when(is_active, |group| {
                group.border_color(rgb(tag_color(active.tag)).opacity(ACTIVE_GROUP_BORDER_OPACITY))
            })
            .children(group.iter().map(|index| self.render_chip(slot, *index, cx)))
    }

    fn render_chip(&self, slot: Slot, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let name = slot.parts()[index].name;
        let active = self.comparison.active();
        let is_selected = active.combo.is_selected(slot, index);
        let other_tags: Vec<ComboTag> = self
            .comparison
            .entries()
            .iter()
            .filter(|entry| entry.tag != active.tag && entry.combo.is_selected(slot, index))
            .map(|entry| entry.tag)
            .collect();
        let mut label = name.to_string();

        for tag in &other_tags {
            label.push_str(", combo ");
            label.push_str(tag.letter());
        }

        div()
            .id((slot.name(), index))
            .role(Role::RadioButton)
            .aria_label(label)
            .aria_toggled(is_selected.into())
            .focusable()
            .tab_stop(true)
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .py(px(CHIP_PADDING_Y))
            .rounded_sm()
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .focus_visible(|chip| chip.border_color(rgb(theme::FOCUS_RING)))
            .when(is_selected, |chip| {
                chip.bg(rgb(tag_color(active.tag)))
                    .text_color(rgb(theme::ON_COMBO_COLOR))
            })
            .when(!is_selected, |chip| {
                chip.hover(|chip| chip.bg(rgb(theme::SURFACE_RAISED)))
            })
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.select(slot, index, cx);
            }))
            .child(name)
            .children(
                other_tags
                    .into_iter()
                    .map(|tag| tag_badge(tag, MARKER_SIZE)),
            )
    }
}
