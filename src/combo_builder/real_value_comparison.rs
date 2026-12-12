use super::{
    measure::{compared_value, reference_for},
    real_values::{ComparedLine, ComparedTable},
    tag_badge::{tag_badge, tag_color},
};
use crate::{combo::Combo, comparison::ComboEntry, theme};
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, rgb};

const LABEL_WIDTH: f32 = 160.0;
const ROW_HEIGHT: f32 = 20.0;
const BADGE_SIZE: f32 = 16.0;
const SMALL_TEXT_SIZE: f32 = 11.0;
const IDENTICAL_OPACITY: f32 = 0.4;

const FOOTNOTE: &str = "Speeds are in distance units per frame at 150cc. Values that are the \
    same for every combo are dimmed.";

#[derive(IntoElement)]
pub struct RealValueComparison {
    entries: Vec<ComboEntry>,
    reference_position: Option<usize>,
}

impl RealValueComparison {
    pub fn new(entries: Vec<ComboEntry>, reference_position: Option<usize>) -> Self {
        Self {
            entries,
            reference_position,
        }
    }

    fn render_table(&self, table: ComparedTable) -> Stateful<Div> {
        let title = table.title;

        div()
            .id(title)
            .role(Role::Table)
            .aria_label(title)
            .flex()
            .flex_col()
            .child(
                row_line()
                    .child(
                        label_cell()
                            .text_size(px(SMALL_TEXT_SIZE))
                            .font_weight(FontWeight::BOLD)
                            .child(title.to_uppercase()),
                    )
                    .children(
                        self.entries
                            .iter()
                            .map(|entry| value_cell().child(tag_badge(entry.tag, BADGE_SIZE))),
                    ),
            )
            .children(
                table
                    .lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| self.render_line(title, i, line)),
            )
    }

    fn render_line(&self, title: &'static str, index: usize, line: ComparedLine) -> Stateful<Div> {
        let is_identical = line.is_identical();

        row_line()
            .id((title, index))
            .role(Role::Row)
            .aria_label(format!(
                "{} {}: {}",
                line.label,
                line.qualifier,
                line.texts().join(", ")
            ))
            .when(is_identical, |row| row.opacity(IDENTICAL_OPACITY))
            .child(
                label_cell()
                    .flex()
                    .items_baseline()
                    .gap_1()
                    .child(line.label)
                    .child(
                        div()
                            .text_size(px(SMALL_TEXT_SIZE))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(line.qualifier),
                    ),
            )
            .children(self.entries.iter().zip(&line.measures).enumerate().map(
                |(i, (entry, measure))| {
                    compared_value(
                        value_cell(),
                        *measure,
                        reference_for(&line.measures, self.reference_position, i),
                        tag_color(entry.tag),
                    )
                },
            ))
    }
}

impl RenderOnce for RealValueComparison {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let combos: Vec<Combo> = self.entries.iter().map(|entry| entry.combo).collect();
        let tables: Vec<Stateful<Div>> = ComparedTable::all(&combos)
            .into_iter()
            .map(|table| self.render_table(table))
            .collect();

        div().flex().flex_col().gap_3().children(tables).child(
            div()
                .text_size(px(SMALL_TEXT_SIZE))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(FOOTNOTE),
        )
    }
}

fn row_line() -> Div {
    div().h(px(ROW_HEIGHT)).flex().items_center()
}

fn label_cell() -> Div {
    div().w(px(LABEL_WIDTH)).flex_none()
}

fn value_cell() -> Div {
    div().flex_1().min_w_0()
}
