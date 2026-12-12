use super::{
    ComboBuilder, StatView, bar_comparison::BarComparison, bar_table::BarTable,
    real_value_comparison::RealValueComparison, real_value_sheet::RealValueSheet,
};
use crate::theme;
use gpui::{AnyElement, Context, Div, Role, Stateful, div, prelude::*, px, rgb, transparent_black};

const PANEL_WIDTH: f32 = 440.0;
const TABS_PADDING: f32 = 3.0;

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
            .child(self.render_stat_view(cx))
    }

    fn render_stat_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let entries = self.comparison.entries();

        match (self.stat_view, entries) {
            (StatView::Bars, [entry]) => BarTable::new(entry.combo).into_any_element(),
            (StatView::Bars, _) => BarComparison::new(entries.to_vec()).into_any_element(),
            (StatView::RealValues, [entry]) => RealValueSheet::new(entry.combo).into_any_element(),
            (StatView::RealValues, _) => {
                RealValueComparison::new(entries.to_vec()).into_any_element()
            }
            (StatView::Coins, _) => self.render_coin_sheet(cx).into_any_element(),
        }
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
