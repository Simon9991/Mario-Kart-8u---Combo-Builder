mod bar_comparison;
mod bar_table;
mod coin_sheet;
mod combo_bar;
mod measure;
mod part_picker;
mod real_value_comparison;
mod real_value_sheet;
mod real_values;
mod speed_chart;
mod stat_panel;
mod tag_badge;

use crate::{
    coins::CoinCalculator,
    comparison::{ComboTag, Comparison},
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
    Coins,
}

impl StatView {
    const ALL: [Self; 3] = [Self::Bars, Self::RealValues, Self::Coins];

    fn name(self) -> &'static str {
        match self {
            Self::Bars => "Bars",
            Self::RealValues => "Real values",
            Self::Coins => "Coins",
        }
    }
}

pub struct ComboBuilder {
    comparison: Comparison,
    stat_groups: [Vec<Vec<usize>>; SLOT_COUNT],
    stat_view: StatView,
    coin_calculator: CoinCalculator,
    focus_handle: FocusHandle,
}

impl ComboBuilder {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        window.focus(&focus_handle, cx);

        Self {
            comparison: Comparison::default(),
            stat_groups: Slot::ALL.map(Slot::stat_groups),
            stat_view: StatView::default(),
            coin_calculator: CoinCalculator::default(),
            focus_handle,
        }
    }

    pub fn select(&mut self, slot: Slot, index: usize, cx: &mut Context<Self>) {
        self.comparison.active_combo_mut().select(slot, index);
        cx.notify();
    }

    pub fn activate_combo(&mut self, tag: ComboTag, cx: &mut Context<Self>) {
        self.comparison.activate(tag);
        cx.notify();
    }

    pub fn add_combo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.comparison.add();
        // the add button disappears once the comparison is full, taking the focus with it
        if self.comparison.is_full() {
            window.focus(&self.focus_handle, cx);
        }
        cx.notify();
    }

    pub fn remove_combo(&mut self, tag: ComboTag, window: &mut Window, cx: &mut Context<Self>) {
        self.comparison.remove(tag);
        // the clicked remove button is gone, keep the keyboard focus inside the app
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn set_reference(&mut self, reference: Option<ComboTag>, cx: &mut Context<Self>) {
        self.comparison.set_reference(reference);
        cx.notify();
    }

    pub fn show_stat_view(&mut self, stat_view: StatView, cx: &mut Context<Self>) {
        self.stat_view = stat_view;
        cx.notify();
    }

    pub fn step_coin_calculator(
        &mut self,
        apply: fn(&mut CoinCalculator, i32),
        step: i32,
        cx: &mut Context<Self>,
    ) {
        apply(&mut self.coin_calculator, step);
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
            .flex_col()
            .bg(rgb(theme::BACKGROUND))
            .text_color(rgb(theme::TEXT))
            .text_size(px(TEXT_SIZE))
            .child(self.render_combo_bar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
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
                            .children(self.render_editing_hint())
                            .children(Slot::ALL.map(|slot| self.render_picker(slot, cx))),
                    )
                    .child(self.render_stat_panel(cx)),
            )
    }
}
