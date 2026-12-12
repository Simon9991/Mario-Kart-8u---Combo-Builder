mod bar_table;
mod part_picker;
mod real_value_sheet;
mod real_values;
mod stat_panel;

use crate::{
    combo::Combo,
    data::{SLOT_COUNT, Slot},
    theme,
};
use gpui::{Context, FocusHandle, Role, Window, actions, div, prelude::*, px, rgb};

actions!(combo_builder, [FocusNext, FocusPrevious]);

const TEXT_SIZE: f32 = 13.0;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum StatView {
    #[default]
    Bars,
    RealValues,
}

impl StatView {
    const ALL: [Self; 2] = [Self::Bars, Self::RealValues];

    fn name(self) -> &'static str {
        match self {
            Self::Bars => "Bars",
            Self::RealValues => "Real values",
        }
    }
}

pub struct ComboBuilder {
    combo: Combo,
    stat_groups: [Vec<Vec<usize>>; SLOT_COUNT],
    stat_view: StatView,
    focus_handle: FocusHandle,
}

impl ComboBuilder {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        window.focus(&focus_handle, cx);

        Self {
            combo: Combo::default(),
            stat_groups: Slot::ALL.map(Slot::stat_groups),
            stat_view: StatView::default(),
            focus_handle,
        }
    }

    pub fn select(&mut self, slot: Slot, index: usize, cx: &mut Context<Self>) {
        self.combo.select(slot, index);
        cx.notify();
    }

    pub fn show_stat_view(&mut self, stat_view: StatView, cx: &mut Context<Self>) {
        self.stat_view = stat_view;
        cx.notify();
    }
}

impl Render for ComboBuilder {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("combo-builder")
            .role(Role::Application)
            .aria_label("MK8 Combo Builder")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .size_full()
            .flex()
            .bg(rgb(theme::BACKGROUND))
            .text_color(rgb(theme::TEXT))
            .text_size(px(TEXT_SIZE))
            .child(
                div()
                    .id("part-pickers")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_4()
                    .children(Slot::ALL.map(|slot| self.render_picker(slot, cx))),
            )
            .child(self.render_stat_panel(cx))
    }
}
