use crate::{
    combo::{Combo, MAX_POINTS},
    data::{Slot, Stat},
    theme,
};
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, rgb};

const PANEL_WIDTH: f32 = 440.0;
const LABEL_WIDTH: f32 = 124.0;
const POINTS_WIDTH: f32 = 20.0;
const VALUE_WIDTH: f32 = 40.0;
const ROW_HEIGHT: f32 = 24.0;
const SEGMENT_HEIGHT: f32 = 10.0;
const SEGMENT_GAP: f32 = 2.0;
const SMALL_TEXT_SIZE: f32 = 11.0;

const MIN_IN_GAME_VALUE: f64 = 1.0;
const MAX_IN_GAME_VALUE: f64 = 5.75;

const FOOTNOTE: &str = "Values match the in-game bars. One segment is one point, worth 0.25. \
    Ground speed, acceleration, weight, ground handling and traction are the five bars \
    shown in game, the others are hidden stats.";

const SECTIONS: [StatSection; 3] = [
    StatSection {
        title: "Speed",
        color: theme::SPEED,
        rows: &[
            StatRow::new(Stat::GroundSpeed, "Ground"),
            StatRow::new(Stat::WaterSpeed, "Water"),
            StatRow::new(Stat::AntiGravitySpeed, "Anti-gravity"),
            StatRow::new(Stat::AirSpeed, "Air"),
        ],
    },
    StatSection {
        title: "Handling",
        color: theme::HANDLING,
        rows: &[
            StatRow::new(Stat::GroundHandling, "Ground"),
            StatRow::new(Stat::WaterHandling, "Water"),
            StatRow::new(Stat::AntiGravityHandling, "Anti-gravity"),
            StatRow::new(Stat::AirHandling, "Air"),
        ],
    },
    StatSection {
        title: "General",
        color: theme::GENERAL,
        rows: &[
            StatRow::new(Stat::Acceleration, "Acceleration"),
            StatRow::new(Stat::MiniTurbo, "Mini-turbo"),
            StatRow::new(Stat::Weight, "Weight"),
            StatRow::new(Stat::OffRoadTraction, "Traction"),
            StatRow::new(Stat::OnRoadTraction, "On-road traction"),
        ],
    },
];

struct StatRow {
    stat: Stat,
    label: &'static str,
}

impl StatRow {
    const fn new(stat: Stat, label: &'static str) -> Self {
        Self { stat, label }
    }
}

struct StatSection {
    title: &'static str,
    color: u32,
    rows: &'static [StatRow],
}

#[derive(IntoElement)]
pub struct StatPanel {
    combo: Combo,
}

impl StatPanel {
    pub fn new(combo: Combo) -> Self {
        Self { combo }
    }

    fn render_summary(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .children(Slot::ALL.map(|slot| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .w(px(POINTS_WIDTH))
                            .h(px(POINTS_WIDTH))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_sm()
                            .bg(rgb(theme::SURFACE_RAISED))
                            .text_size(px(SMALL_TEXT_SIZE))
                            .font_weight(FontWeight::BOLD)
                            .child(slot_initial(slot)),
                    )
                    .child(
                        div()
                            .w(px(52.0))
                            .flex_none()
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(slot.name()),
                    )
                    .child(self.combo.part(slot).name)
            }))
    }

    fn render_table_header(&self) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(SMALL_TEXT_SIZE))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(theme::TEXT_MUTED))
            .child(div().w(px(LABEL_WIDTH)).flex_none().child("POINTS"))
            .children(Slot::ALL.map(|slot| points_cell().child(slot_initial(slot))))
            .child(div().flex_1())
            .child(value_cell().child("VALUE"))
    }

    fn render_section(&self, section: &StatSection) -> Div {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .pb_1()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(section.color))
                    .child(section.title.to_uppercase()),
            )
            .children(
                section
                    .rows
                    .iter()
                    .map(|row| self.render_row(row, section.color)),
            )
    }

    fn render_row(&self, row: &StatRow, color: u32) -> Stateful<Div> {
        let points = self.combo.points(row.stat);
        let value = self.combo.in_game_value(row.stat);

        div()
            .id(("stat", row.stat as usize))
            .role(Role::Meter)
            .aria_label(row.stat.name())
            .aria_numeric_value(f64::from(value))
            .aria_min_numeric_value(MIN_IN_GAME_VALUE)
            .aria_max_numeric_value(MAX_IN_GAME_VALUE)
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .gap_2()
            .child(div().w(px(LABEL_WIDTH)).flex_none().child(row.label))
            .children(Slot::ALL.map(|slot| {
                points_cell()
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(self.combo.part(slot).points_for(row.stat).to_string())
            }))
            .child(render_bar(points, color))
            .child(
                value_cell()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{value:.2}")),
            )
    }
}

impl RenderOnce for StatPanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("stat-panel")
            .w(px(PANEL_WIDTH))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .bg(rgb(theme::SURFACE))
            .border_l_1()
            .border_color(rgb(theme::BORDER))
            .child(self.render_summary())
            .child(self.render_table_header())
            .children(SECTIONS.iter().map(|section| self.render_section(section)))
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(FOOTNOTE),
            )
    }
}

fn slot_initial(slot: Slot) -> &'static str {
    &slot.name()[..1]
}

fn points_cell() -> Div {
    div()
        .w(px(POINTS_WIDTH))
        .flex_none()
        .flex()
        .justify_center()
}

fn value_cell() -> Div {
    div().w(px(VALUE_WIDTH)).flex_none().flex().justify_end()
}

fn render_bar(points: u8, color: u32) -> Div {
    div()
        .flex_1()
        .flex()
        .gap(px(SEGMENT_GAP))
        .children((0..MAX_POINTS).map(|i| {
            div()
                .flex_1()
                .h(px(SEGMENT_HEIGHT))
                .rounded(px(2.0))
                .bg(rgb(theme::BAR_TRACK))
                .when(i < points, |segment| segment.bg(rgb(color)))
        }))
}
