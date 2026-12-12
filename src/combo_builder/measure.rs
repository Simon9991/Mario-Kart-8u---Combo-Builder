use crate::theme;
use gpui::{Div, prelude::*, rgb};

const EQUAL_TEXT: &str = "=";
const SHORTEST_DIFFERENCE_PRECISION: f32 = 1000.0;

#[derive(Clone, Copy)]
pub struct Measure {
    value: f32,
    decimals: Option<usize>,
}

impl Measure {
    pub fn fixed(value: f32, decimals: usize) -> Self {
        Self {
            value,
            decimals: Some(decimals),
        }
    }

    // shown with as few decimals as the value needs
    pub fn shortest(value: f32) -> Self {
        Self {
            value,
            decimals: None,
        }
    }

    pub fn text(&self) -> String {
        match self.decimals {
            Some(decimals) => format!("{:.decimals$}", self.value),
            None => self.value.to_string(),
        }
    }

    // `None` when both measures are displayed the same
    pub fn difference_text(&self, reference: &Self) -> Option<String> {
        let difference = self.value - reference.value;

        if self.text() == reference.text() {
            return None;
        }

        Some(match self.decimals {
            Some(decimals) => format!("{difference:+.decimals$}"),
            None => {
                let rounded = (difference * SHORTEST_DIFFERENCE_PRECISION).round()
                    / SHORTEST_DIFFERENCE_PRECISION;

                format!("{rounded:+}")
            }
        })
    }
}

// fills a value cell with the measure, or with its gap to the reference when there is one
pub fn compared_value(cell: Div, measure: Measure, reference: Option<Measure>, color: u32) -> Div {
    let Some(reference) = reference else {
        return cell.text_color(rgb(color)).child(measure.text());
    };

    match measure.difference_text(&reference) {
        Some(difference) => cell.text_color(rgb(color)).child(difference),
        None => cell.text_color(rgb(theme::TEXT_MUTED)).child(EQUAL_TEXT),
    }
}

// the reference to compare the measure at `index` with: none for the reference itself
pub fn reference_for(
    measures: &[Measure],
    reference_position: Option<usize>,
    index: usize,
) -> Option<Measure> {
    reference_position
        .filter(|position| *position != index)
        .and_then(|position| measures.get(position).copied())
}
