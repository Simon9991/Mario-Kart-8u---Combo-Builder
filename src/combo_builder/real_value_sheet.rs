use super::real_values::{RealValueRow, RealValueTable};
use crate::{combo::Combo, theme};
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, rgb};

const LABEL_WIDTH: f32 = 124.0;
const COMPACT_LABEL_WIDTH: f32 = 52.0;
const ROW_HEIGHT: f32 = 20.0;
const SMALL_TEXT_SIZE: f32 = 11.0;

const FOOTNOTE: &str = "Speeds are in distance units per frame at 150cc.";

#[derive(IntoElement)]
pub struct RealValueSheet {
    combo: Combo,
}

impl RealValueSheet {
    pub fn new(combo: Combo) -> Self {
        Self { combo }
    }
}

impl RenderOnce for RealValueSheet {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(RealValueTable::all(&self.combo).map(render_table))
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(FOOTNOTE),
            )
    }
}

fn render_table(table: RealValueTable) -> Stateful<Div> {
    let column_count = table.column_count();

    div()
        .id(table.title)
        .role(Role::Table)
        .aria_label(table.title)
        .flex()
        .flex_col()
        .child(
            row_line()
                .text_size(px(SMALL_TEXT_SIZE))
                .child(
                    label_cell(table.is_compact)
                        .whitespace_nowrap()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(table.color))
                        .child(table.title.to_uppercase()),
                )
                .children(render_cells(
                    table.columns.iter().map(|column| column.to_string()),
                    column_count,
                ))
                .text_color(rgb(theme::TEXT_MUTED)),
        )
        .children(
            table
                .rows
                .into_iter()
                .enumerate()
                .map(|(i, row)| render_row(table.title, i, row, table.is_compact, column_count)),
        )
}

fn render_row(
    table_title: &'static str,
    index: usize,
    row: RealValueRow,
    is_compact: bool,
    column_count: usize,
) -> Stateful<Div> {
    let texts = row.texts();

    row_line()
        .id((table_title, index))
        .role(Role::Row)
        .aria_label(format!("{} {}", row.label, texts.join(", ")))
        .when(row.is_header(), |line| {
            line.text_size(px(SMALL_TEXT_SIZE))
                .text_color(rgb(theme::TEXT_MUTED))
        })
        .child(label_cell(is_compact).child(row.label))
        .children(render_cells(texts.into_iter(), column_count))
}

// pads with empty cells so every line of a table has the same columns
fn render_cells(cells: impl Iterator<Item = String>, column_count: usize) -> Vec<Div> {
    cells
        .map(Some)
        .chain(std::iter::repeat(None))
        .take(column_count)
        .map(|cell| div().flex_1().min_w_0().children(cell))
        .collect()
}

fn row_line() -> Div {
    div().h(px(ROW_HEIGHT)).flex().items_center()
}

fn label_cell(is_compact: bool) -> Div {
    div()
        .w(px(LABEL_WIDTH))
        .flex_none()
        .when(is_compact, |label| label.w(px(COMPACT_LABEL_WIDTH)))
}
