use crate::{
    combo::{Combo, MAX_POINTS},
    data::{Slot, Stat},
    theme,
};
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, rgb};

const LABEL_WIDTH: f32 = 124.0;
const POINTS_WIDTH: f32 = 20.0;
const VALUE_WIDTH: f32 = 40.0;
const ROW_HEIGHT: f32 = 24.0;
const SEGMENT_HEIGHT: f32 = 10.0;
const SEGMENT_GAP: f32 = 2.0;
const SMALL_TEXT_SIZE: f32 = 11.0;

pub(super) const MIN_IN_GAME_VALUE: f64 = 1.0;
pub(super) const MAX_IN_GAME_VALUE: f64 = 5.75;

const FOOTNOTE: &str = "Values match the in-game bars. One segment is one point, worth 0.25. \
    Ground speed, acceleration, weight, ground handling and traction are the five bars \
    shown in game, the others are hidden stats.";

pub(super) const SECTIONS: [BarSection; 3] = [
    BarSection {
        title: "Speed",
        color: theme::SPEED,
        rows: &[
            BarRow::new(Stat::GroundSpeed, "Ground"),
            BarRow::new(Stat::WaterSpeed, "Water"),
            BarRow::new(Stat::AntiGravitySpeed, "Anti-gravity"),
            BarRow::new(Stat::AirSpeed, "Air"),
        ],
    },
    BarSection {
        title: "Handling",
        color: theme::HANDLING,
        rows: &[
            BarRow::new(Stat::GroundHandling, "Ground"),
            BarRow::new(Stat::WaterHandling, "Water"),
            BarRow::new(Stat::AntiGravityHandling, "Anti-gravity"),
            BarRow::new(Stat::AirHandling, "Air"),
        ],
    },
    BarSection {
        title: "General",
        color: theme::GENERAL,
        rows: &[
            BarRow::new(Stat::Acceleration, "Acceleration"),
            BarRow::new(Stat::MiniTurbo, "Mini-turbo"),
            BarRow::new(Stat::Weight, "Weight"),
            BarRow::new(Stat::OffRoadTraction, "Traction"),
            BarRow::new(Stat::OnRoadTraction, "On-road traction"),
        ],
    },
];

pub(super) struct BarRow {
    pub(super) stat: Stat,
    pub(super) label: &'static str,
}

impl BarRow {
    const fn new(stat: Stat, label: &'static str) -> Self {
        Self { stat, label }
    }
}

pub(super) struct BarSection {
    pub(super) title: &'static str,
    color: u32,
    pub(super) rows: &'static [BarRow],
}

#[derive(IntoElement)]
pub struct BarTable {
    combo: Combo,
}

impl BarTable {
    pub fn new(combo: Combo) -> Self {
        Self { combo }
    }

    fn render_header(&self) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(SMALL_TEXT_SIZE))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(theme::TEXT_MUTED))
            .child(div().w(px(LABEL_WIDTH)).flex_none().child("POINTS"))
            .children(Slot::ALL.map(|slot| points_cell().child(slot.initial())))
            .child(div().flex_1())
            .child(value_cell().child("VALUE"))
    }

    fn render_section(&self, section: &BarSection) -> Div {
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

    fn render_row(&self, row: &BarRow, color: u32) -> Stateful<Div> {
        let points = self.combo.points(row.stat);
        let value = self.combo.in_game_value(row.stat);

        div()
            .id(("bar", row.stat as usize))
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

impl RenderOnce for BarTable {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.render_header())
            .children(SECTIONS.iter().map(|section| self.render_section(section)))
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(FOOTNOTE),
            )
    }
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
