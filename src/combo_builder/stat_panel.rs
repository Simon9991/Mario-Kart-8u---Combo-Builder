use super::{
    ComboBuilder, StatView, bar_comparison::BarComparison, bar_table::BarTable,
    real_value_comparison::RealValueComparison, real_value_sheet::RealValueSheet,
    tag_badge::tag_badge,
};
use crate::{comparison::ComboTag, theme};
use gpui::{AnyElement, Context, Div, Role, Stateful, div, prelude::*, px, rgb, transparent_black};

const PANEL_WIDTH: f32 = 440.0;
const TABS_PADDING: f32 = 3.0;
const REFERENCE_BADGE_SIZE: f32 = 16.0;
const REFERENCE_OPTION_PADDING_Y: f32 = 2.0;
const SMALL_TEXT_SIZE: f32 = 11.0;

impl ComboBuilder {
    pub(super) fn render_stat_panel(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("stat-panel")
            .w(px(PANEL_WIDTH))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(theme::SURFACE))
            .border_l_1()
            .border_color(rgb(theme::BORDER))
            .child(self.render_view_tabs(cx))
            .children(self.render_reference_picker(cx))
            .child(self.render_stat_view(cx))
    }

    fn render_stat_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let entries = self.comparison.entries();
        let reference_position = self.comparison.reference_position();

        match (self.stat_view, entries) {
            (StatView::Bars, [entry]) => BarTable::new(entry.combo).into_any_element(),
            (StatView::Bars, _) => {
                BarComparison::new(entries.to_vec(), reference_position).into_any_element()
            }
            (StatView::RealValues, [entry]) => RealValueSheet::new(entry.combo).into_any_element(),
            (StatView::RealValues, _) => {
                RealValueComparison::new(entries.to_vec(), reference_position).into_any_element()
            }
            (StatView::Coins, _) => self.render_coin_sheet(cx).into_any_element(),
        }
    }

    // the coins tab already shows differences of its own, between two coin counts
    fn render_reference_picker(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let reference = self.comparison.reference();
        let options: Vec<Option<ComboTag>> = [None]
            .into_iter()
            .chain(
                self.comparison
                    .entries()
                    .iter()
                    .map(|entry| Some(entry.tag)),
            )
            .collect();

        if self.comparison.is_single() || self.stat_view == StatView::Coins {
            return None;
        }

        Some(
            div()
                .id("reference-picker")
                .role(Role::RadioGroup)
                .aria_label("Show differences from")
                .flex()
                .items_center()
                .gap_1()
                .text_size(px(SMALL_TEXT_SIZE))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(div().pr_1().child("Differences from"))
                .children(
                    options.into_iter().map(|option| {
                        self.render_reference_option(option, option == reference, cx)
                    }),
                ),
        )
    }

    fn render_reference_option(
        &self,
        option: Option<ComboTag>,
        is_selected: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (id, label) = match option {
            Some(tag) => (tag as usize + 1, format!("Combo {}", tag.letter())),
            None => (0, "None".to_string()),
        };

        div()
            .id(("reference", id))
            .role(Role::RadioButton)
            .aria_label(label)
            .aria_toggled(is_selected.into())
            .focusable()
            .tab_stop(true)
            .flex()
            .items_center()
            .px_2()
            .py(px(REFERENCE_OPTION_PADDING_Y))
            .rounded_sm()
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .focus_visible(|option| option.border_color(rgb(theme::FOCUS_RING)))
            .when(is_selected, |option| {
                option
                    .bg(rgb(theme::SURFACE_RAISED))
                    .border_color(rgb(theme::TEXT_MUTED))
                    .text_color(rgb(theme::TEXT))
            })
            .when(!is_selected, |option| {
                option.hover(|option| option.bg(rgb(theme::BACKGROUND)))
            })
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.set_reference(option, cx);
            }))
            .map(|element| match option {
                Some(tag) => element.child(tag_badge(tag, REFERENCE_BADGE_SIZE)),
                None => element.child("None"),
            })
    }

    fn render_view_tabs(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("stat-views")
            .role(Role::TabList)
            .aria_label("Stat views")
            .flex()
            .gap_1()
            .p(px(TABS_PADDING))
            .rounded_md()
            .bg(rgb(theme::BACKGROUND))
            .children(StatView::ALL.map(|stat_view| self.render_view_tab(stat_view, cx)))
    }

    fn render_view_tab(&self, stat_view: StatView, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_selected = self.stat_view == stat_view;

        div()
            .id(("stat-view", stat_view as usize))
            .role(Role::Tab)
            .aria_label(stat_view.name())
            .aria_selected(is_selected)
            .focusable()
            .tab_stop(true)
            .flex_1()
            .flex()
            .justify_center()
            .py_1()
            .rounded_sm()
            .border_1()
            .border_color(transparent_black())
            .cursor_pointer()
            .text_color(rgb(theme::TEXT_MUTED))
            .focus_visible(|tab| tab.border_color(rgb(theme::FOCUS_RING)))
            .when(is_selected, |tab| {
                tab.bg(rgb(theme::SURFACE_RAISED))
                    .text_color(rgb(theme::TEXT))
            })
            .when(!is_selected, |tab| {
                tab.hover(|tab| tab.text_color(rgb(theme::TEXT)))
            })
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.show_stat_view(stat_view, cx);
            }))
            .child(stat_view.name())
    }
}
