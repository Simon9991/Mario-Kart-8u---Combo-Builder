use super::ComboBuilder;
use crate::{data::Slot, theme};
use gpui::{Context, Div, FontWeight, Role, Stateful, div, prelude::*, px, rgb, transparent_black};

const HEADER_TEXT_SIZE: f32 = 11.0;
const GROUP_GAP: f32 = 6.0;
const GROUP_PADDING: f32 = 3.0;
const CHIP_PADDING_Y: f32 = 2.0;

impl ComboBuilder {
    pub(super) fn render_picker(&self, slot: Slot, cx: &mut Context<Self>) -> Stateful<Div> {
        let groups = &self.stat_groups[slot as usize];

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
                            .text_color(rgb(theme::ACCENT))
                            .child(self.combo.part(slot).name),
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
        let is_active = group
            .iter()
            .any(|index| self.combo.is_selected(slot, *index));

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
                group.border_color(rgb(theme::ACCENT_BORDER))
            })
            .children(group.iter().map(|index| self.render_chip(slot, *index, cx)))
    }

    fn render_chip(&self, slot: Slot, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let name = slot.parts()[index].name;
        let is_selected = self.combo.is_selected(slot, index);

        div()
            .id((slot.name(), index))
            .role(Role::RadioButton)
            .aria_label(name)
            .aria_toggled(is_selected.into())
            .focusable()
            .tab_stop(true)
            .px_2()
            .py(px(CHIP_PADDING_Y))
            .rounded_sm()
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .focus_visible(|chip| chip.border_color(rgb(theme::FOCUS_RING)))
            .when(is_selected, |chip| {
                chip.bg(rgb(theme::ACCENT))
                    .text_color(rgb(theme::ACCENT_TEXT))
            })
            .when(!is_selected, |chip| {
                chip.hover(|chip| chip.bg(rgb(theme::SURFACE_RAISED)))
            })
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.select(slot, index, cx);
            }))
            .child(name)
    }
}
