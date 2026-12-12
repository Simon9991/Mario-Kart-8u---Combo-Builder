use super::{
    bar_table::{BarRow, BarSection, MAX_IN_GAME_VALUE, MIN_IN_GAME_VALUE, SECTIONS},
    measure::{Measure, compared_value, reference_for},
    tag_badge::{tag_badge, tag_color},
};
use crate::{
    combo::MAX_POINTS,
    comparison::{ComboEntry, MAX_COMBO_COUNT},
    data::Stat,
    theme,
};
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, relative, rgb};

const LABEL_WIDTH: f32 = 108.0;
const VALUE_WIDTH: f32 = 42.0;
const ROW_HEIGHT: f32 = 28.0;
const BARS_HEIGHT: f32 = 20.0;
const BAR_GAP: f32 = 2.0;
const BAR_RADIUS: f32 = 2.0;
const BADGE_SIZE: f32 = 16.0;
const SMALL_TEXT_SIZE: f32 = 11.0;
const IDENTICAL_OPACITY: f32 = 0.4;
const IN_GAME_VALUE_DECIMALS: usize = 2;

const FOOTNOTE: &str = "Values match the in-game bars. Stats where every combo has the same \
    value are dimmed.";

#[derive(IntoElement)]
pub struct BarComparison {
    entries: Vec<ComboEntry>,
    reference_position: Option<usize>,
}

impl BarComparison {
    pub fn new(entries: Vec<ComboEntry>, reference_position: Option<usize>) -> Self {
        Self {
            entries,
            reference_position,
        }
    }

    fn render_header(&self) -> Div {
        let reference = self
            .reference_position
            .and_then(|position| self.entries.get(position));
        let title = match reference {
            Some(entry) => format!("DIFFERENCE FROM {}", entry.tag.letter()),
            None => "IN-GAME VALUE".to_string(),
        };

        div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(SMALL_TEXT_SIZE))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(theme::TEXT_MUTED))
            .child(div().flex_1().child(title))
            .children(
                self.entries
                    .iter()
                    .map(|entry| value_cell().child(tag_badge(entry.tag, BADGE_SIZE))),
            )
    }

    fn render_section(&self, section: &BarSection) -> Div {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .child(section.title.to_uppercase()),
            )
            .children(section.rows.iter().map(|row| self.render_row(row)))
    }

    fn render_row(&self, row: &BarRow) -> Div {
        let stat = row.stat;
        let mut points = self.entries.iter().map(|entry| entry.combo.points(stat));
        let first_points = points.next();
        let is_identical = points.all(|points| Some(points) == first_points);
        let measures: Vec<Measure> = self
            .entries
            .iter()
            .map(|entry| Measure::fixed(entry.combo.in_game_value(stat), IN_GAME_VALUE_DECIMALS))
            .collect();

        div()
            .h(px(ROW_HEIGHT))
            .flex()
            .items_center()
            .gap_2()
            .when(is_identical, |line| line.opacity(IDENTICAL_OPACITY))
            .child(div().w(px(LABEL_WIDTH)).flex_none().child(row.label))
            .child(
                div()
                    .flex_1()
                    .h(px(BARS_HEIGHT))
                    .flex()
                    .flex_col()
                    .gap(px(BAR_GAP))
                    .children(self.entries.iter().map(|entry| render_bar(stat, entry))),
            )
            .children(self.entries.iter().zip(&measures).enumerate().map(
                |(i, (entry, measure))| {
                    compared_value(
                        value_cell().font_weight(FontWeight::SEMIBOLD),
                        *measure,
                        reference_for(&measures, self.reference_position, i),
                        tag_color(entry.tag),
                    )
                },
            ))
    }
}

impl RenderOnce for BarComparison {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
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

fn value_cell() -> Div {
    div().w(px(VALUE_WIDTH)).flex_none().flex().justify_end()
}

fn render_bar(stat: Stat, entry: &ComboEntry) -> Stateful<Div> {
    let points = entry.combo.points(stat).min(MAX_POINTS);
    let value = entry.combo.in_game_value(stat);

    div()
        .id((
            "compared-bar",
            stat as usize * MAX_COMBO_COUNT + entry.tag as usize,
        ))
        .role(Role::Meter)
        .aria_label(format!("{}, combo {}", stat.name(), entry.tag.letter()))
        .aria_numeric_value(f64::from(value))
        .aria_min_numeric_value(MIN_IN_GAME_VALUE)
        .aria_max_numeric_value(MAX_IN_GAME_VALUE)
        .flex_1()
        .w_full()
        .rounded(px(BAR_RADIUS))
        .bg(rgb(theme::BAR_TRACK))
        .child(
            div()
                .h_full()
                .w(relative(f32::from(points) / f32::from(MAX_POINTS)))
                .rounded(px(BAR_RADIUS))
                .bg(rgb(tag_color(entry.tag))),
        )
}
