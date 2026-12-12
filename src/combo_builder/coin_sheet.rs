use super::{
    ComboBuilder,
    speed_chart::{SpeedChart, SpeedScale},
    tag_badge::{tag_badge, tag_color},
};
use crate::{
    coins::{CoinCalculator, MAX_COINS, MAX_SECONDS, MIN_SECONDS, Surface},
    theme,
};
use gpui::{
    ClickEvent, Context, Div, FontWeight, Role, Stateful, div, prelude::*, px, rgb,
    transparent_black,
};

const LABEL_WIDTH: f32 = 172.0;
const ROW_HEIGHT: f32 = 20.0;
const BADGE_SIZE: f32 = 16.0;
const SMALL_TEXT_SIZE: f32 = 11.0;
const STEP_BUTTON_HEIGHT: f32 = 24.0;
const STEP_BUTTON_MIN_WIDTH: f32 = 26.0;
const STEPPER_VALUE_WIDTH: f32 = 44.0;
const DISABLED_OPACITY: f32 = 0.35;
const IDENTICAL_OPACITY: f32 = 0.4;

const COIN_STEPS: &[i32] = &[-1, 1];
const SECOND_STEPS: &[i32] = &[-5, -1, 1, 5];

const FOOTNOTE: &str = "Speeds are in distance units per frame at 150cc. The game stores the \
    speed with 0 and with 10 coins, the values in between assume that each coin adds the same \
    amount. The time difference assumes top speed the whole way and is the same in every engine \
    class. Gliding speed has a single value in the game data, so it is not shown here.";

struct Stepper {
    id: &'static str,
    label: &'static str,
    value: u32,
    text: String,
    min: u32,
    max: u32,
    steps: &'static [i32],
    apply: fn(&mut CoinCalculator, i32),
}

struct SheetLine {
    label: String,
    values: Vec<String>,
    is_result: bool,
}

impl ComboBuilder {
    pub(super) fn render_coin_sheet(&self, cx: &mut Context<Self>) -> Div {
        let entries = self.comparison.entries();
        let scale = SpeedScale::fitting(Surface::ALL.into_iter().flat_map(|surface| {
            entries.iter().flat_map(move |entry| {
                [0, MAX_COINS].map(|coins| surface.speed(&entry.combo, coins))
            })
        }));

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.render_calculator(cx))
            .children(Surface::ALL.map(|surface| self.render_surface(surface, scale)))
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(FOOTNOTE),
            )
    }

    fn render_calculator(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let CoinCalculator {
            coins,
            reference_coins,
            seconds,
        } = self.coin_calculator;
        let steppers = [
            Stepper {
                id: "coins",
                label: "Coins",
                value: coins,
                text: coins.to_string(),
                min: 0,
                max: MAX_COINS,
                steps: COIN_STEPS,
                apply: CoinCalculator::step_coins,
            },
            Stepper {
                id: "reference-coins",
                label: "Instead of",
                value: reference_coins,
                text: reference_coins.to_string(),
                min: 0,
                max: MAX_COINS,
                steps: COIN_STEPS,
                apply: CoinCalculator::step_reference_coins,
            },
            Stepper {
                id: "seconds",
                label: "For",
                value: seconds,
                text: format!("{seconds} s"),
                min: MIN_SECONDS,
                max: MAX_SECONDS,
                steps: SECOND_STEPS,
                apply: CoinCalculator::step_seconds,
            },
        ];

        div()
            .id("coin-calculator")
            .role(Role::Group)
            .aria_label("Coin calculator")
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .rounded_md()
            .bg(rgb(theme::BACKGROUND))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .children(steppers.map(|stepper| self.render_stepper(stepper, cx))),
            )
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(format!(
                        "Time lost (+) or gained (-) with {coins} coins instead of \
                        {reference_coins}, over the distance driven in {seconds} s with \
                        {reference_coins} coins."
                    )),
            )
    }

    fn render_stepper(&self, stepper: Stepper, cx: &mut Context<Self>) -> Div {
        let (decrements, increments): (Vec<i32>, Vec<i32>) =
            stepper.steps.iter().partition(|step| **step < 0);
        let decrement_buttons: Vec<Stateful<Div>> = decrements
            .into_iter()
            .map(|step| self.render_step_button(&stepper, step, cx))
            .collect();
        let increment_buttons: Vec<Stateful<Div>> = increments
            .into_iter()
            .map(|step| self.render_step_button(&stepper, step, cx))
            .collect();

        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(px(SMALL_TEXT_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(stepper.label.to_uppercase()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .children(decrement_buttons)
                    .child(
                        div()
                            .w(px(STEPPER_VALUE_WIDTH))
                            .flex()
                            .justify_center()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(stepper.text),
                    )
                    .children(increment_buttons),
            )
    }

    fn render_step_button(
        &self,
        stepper: &Stepper,
        step: i32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let apply = stepper.apply;
        let is_enabled = if step < 0 {
            stepper.value > stepper.min
        } else {
            stepper.value < stepper.max
        };
        let on_click = cx.listener(move |this, _event: &ClickEvent, _window, cx| {
            this.step_coin_calculator(apply, step, cx);
        });

        div()
            .id((
                stepper.id,
                step.unsigned_abs() as usize * 2 + usize::from(step > 0),
            ))
            .role(Role::Button)
            .aria_label(format!("{}: {step:+}", stepper.label))
            .h(px(STEP_BUTTON_HEIGHT))
            .min_w(px(STEP_BUTTON_MIN_WIDTH))
            .px_1()
            .flex()
            .items_center()
            .justify_center()
            .rounded_sm()
            .border_1()
            .border_color(transparent_black())
            .bg(rgb(theme::SURFACE_RAISED))
            .text_size(px(SMALL_TEXT_SIZE))
            .when(is_enabled, |button| {
                button
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .focus_visible(|button| button.border_color(rgb(theme::FOCUS_RING)))
                    .hover(|button| button.bg(rgb(theme::BORDER)))
                    .on_click(on_click)
            })
            .when(!is_enabled, |button| button.opacity(DISABLED_OPACITY))
            .child(format!("{step:+}"))
    }

    fn render_surface(&self, surface: Surface, scale: SpeedScale) -> Stateful<Div> {
        let entries = self.comparison.entries();
        let calculator = self.coin_calculator;
        let marked_coins = [calculator.coins, calculator.reference_coins];
        let mut lines = vec![self.speed_line(surface, calculator.coins)];

        if calculator.coins != calculator.reference_coins {
            lines.push(self.speed_line(surface, calculator.reference_coins));
        }
        lines.push(SheetLine {
            label: "Time difference (s)".to_string(),
            values: entries
                .iter()
                .map(|entry| format!("{:+.3}", calculator.time_difference(surface, &entry.combo)))
                .collect(),
            is_result: true,
        });

        div()
            .id(surface.name())
            .role(Role::Group)
            .aria_label(surface.name())
            .flex()
            .flex_col()
            .child(
                row_line()
                    .child(
                        label_cell()
                            .flex()
                            .items_baseline()
                            .gap_1()
                            .text_size(px(SMALL_TEXT_SIZE))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .child(surface.name().to_uppercase()),
                            )
                            .child(
                                div()
                                    .text_color(rgb(theme::TEXT_MUTED))
                                    .child("speed by coins"),
                            ),
                    )
                    .children(
                        entries
                            .iter()
                            .map(|entry| value_cell().child(tag_badge(entry.tag, BADGE_SIZE))),
                    ),
            )
            .child(SpeedChart::new(
                surface,
                entries.to_vec(),
                marked_coins,
                scale,
            ))
            .children(
                lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| self.render_line(surface, i, line)),
            )
    }

    fn speed_line(&self, surface: Surface, coins: u32) -> SheetLine {
        SheetLine {
            label: format!("{coins} coins"),
            values: self
                .comparison
                .entries()
                .iter()
                .map(|entry| format!("{:.2}", surface.speed(&entry.combo, coins)))
                .collect(),
            is_result: false,
        }
    }

    fn render_line(&self, surface: Surface, index: usize, line: SheetLine) -> Stateful<Div> {
        let is_single = self.comparison.is_single();
        let is_identical = !is_single && line.values.windows(2).all(|pair| pair[0] == pair[1]);

        row_line()
            .id((surface.name(), index))
            .role(Role::Row)
            .aria_label(format!(
                "{} {}: {}",
                surface.name(),
                line.label,
                line.values.join(", ")
            ))
            .when(line.is_result, |row| row.font_weight(FontWeight::SEMIBOLD))
            .when(is_identical, |row| row.opacity(IDENTICAL_OPACITY))
            .child(label_cell().child(line.label))
            .children(
                self.comparison
                    .entries()
                    .iter()
                    .zip(line.values)
                    .map(|(entry, value)| {
                        value_cell()
                            .when(!is_single, |cell| {
                                cell.text_color(rgb(tag_color(entry.tag)))
                            })
                            .child(value)
                    }),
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
