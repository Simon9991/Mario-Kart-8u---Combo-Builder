use super::{
    ComboBuilder,
    tag_badge::{tag_badge, tag_color},
};
use crate::{
    comparison::{ComboEntry, ComboTag},
    data::Slot,
    theme,
};
use gpui::{Context, Div, Role, Stateful, div, prelude::*, px, rgb, transparent_black};

const CARD_MAX_WIDTH: f32 = 320.0;
const BADGE_SIZE: f32 = 22.0;
const REMOVE_SIZE: f32 = 22.0;
const SMALL_TEXT_SIZE: f32 = 11.0;

impl ComboBuilder {
    pub(super) fn render_combo_bar(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let cards: Vec<Div> = self
            .comparison
            .entries()
            .iter()
            .map(|entry| self.render_combo_card(entry, cx))
            .collect();
        let add_button = (!self.comparison.is_full()).then(|| self.render_add_button(cx));

        div()
            .id("combo-bar")
            .role(Role::Toolbar)
            .aria_label("Combos to compare")
            .flex_none()
            .flex()
            .gap_2()
            .px_4()
            .py_2()
            .bg(rgb(theme::SURFACE))
            .border_b_1()
            .border_color(rgb(theme::BORDER))
            .children(cards)
            .children(add_button)
    }

    fn render_combo_card(&self, entry: &ComboEntry, cx: &mut Context<Self>) -> Div {
        let tag = entry.tag;
        let is_active = self.comparison.active().tag == tag;
        let remove_button =
            (!self.comparison.is_single()).then(|| self.render_remove_button(tag, cx));

        div()
            .flex_1()
            .min_w_0()
            .max_w(px(CARD_MAX_WIDTH))
            .flex()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(rgb(theme::BORDER))
            .bg(rgb(theme::BACKGROUND))
            .when(is_active, |card| {
                card.border_color(rgb(tag_color(tag)))
                    .bg(rgb(theme::SURFACE_RAISED))
            })
            .child(self.render_combo_button(entry, is_active, cx))
            .children(remove_button)
    }

    fn render_combo_button(
        &self,
        entry: &ComboEntry,
        is_active: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tag = entry.tag;
        let [driver, body, tire, glider] = Slot::ALL.map(|slot| entry.combo.part(slot).name);

        div()
            .id(("combo", tag as usize))
            .role(Role::RadioButton)
            .aria_label(format!(
                "Combo {}: {driver}, {body}, {tire}, {glider}",
                tag.letter()
            ))
            .aria_toggled(is_active.into())
            .focusable()
            .tab_stop(true)
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .focus_visible(|button| button.border_color(rgb(theme::FOCUS_RING)))
            .when(!is_active, |button| {
                button.hover(|button| button.bg(rgb(theme::SURFACE)))
            })
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.activate_combo(tag, cx);
            }))
            .child(tag_badge(tag, BADGE_SIZE))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().child(format!("{driver}, {body}")))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(SMALL_TEXT_SIZE))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(format!("{tire}, {glider}")),
                    ),
            )
    }

    fn render_remove_button(&self, tag: ComboTag, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(("remove-combo", tag as usize))
            .role(Role::Button)
            .aria_label(format!("Remove combo {}", tag.letter()))
            .focusable()
            .tab_stop(true)
            .flex_none()
            .w(px(REMOVE_SIZE))
            .h(px(REMOVE_SIZE))
            .mr_1()
            .flex()
            .items_center()
            .justify_center()
            .rounded_sm()
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .text_color(rgb(theme::TEXT_MUTED))
            .focus_visible(|button| button.border_color(rgb(theme::FOCUS_RING)))
            .hover(|button| button.bg(rgb(theme::BORDER)).text_color(rgb(theme::TEXT)))
            .on_click(cx.listener(move |this, _event, window, cx| {
                this.remove_combo(tag, window, cx);
            }))
            .child("x")
    }

    fn render_add_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = if self.comparison.is_single() {
            "+ Add a combo to compare"
        } else {
            "+ Add combo"
        };

        div()
            .id("add-combo")
            .role(Role::Button)
            .aria_label("Add a combo to compare")
            .focusable()
            .tab_stop(true)
            .flex_none()
            .flex()
            .items_center()
            .px_3()
            .rounded_md()
            .border_1()
            .border_dashed()
            .border_color(rgb(theme::BORDER))
            .cursor_pointer()
            .text_color(rgb(theme::TEXT_MUTED))
            .focus_visible(|button| button.border_color(rgb(theme::FOCUS_RING)))
            .hover(|button| button.text_color(rgb(theme::TEXT)))
            .on_click(cx.listener(|this, _event, window, cx| {
                this.add_combo(window, cx);
            }))
            .child(label)
    }
}
