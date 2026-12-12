use super::tag_badge::tag_color;
use crate::{
    coins::{MAX_COINS, Surface},
    comparison::ComboEntry,
    theme,
};
use gpui::{
    App, Bounds, Div, FontWeight, PathBuilder, Pixels, Role, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};

const CHART_HEIGHT: f32 = 84.0;
const Y_AXIS_WIDTH: f32 = 30.0;
const AXIS_GAP: f32 = 4.0;
// the plot is inset so that the first and last axis labels can be centered on their gridlines
const PLOT_INSET: f32 = 8.0;
const AXIS_TEXT_SIZE: f32 = 10.0;
const LINE_WIDTH: f32 = 2.0;
const MARKER_SIZE: f32 = 8.0;
const MARKER_RING_SIZE: f32 = 12.0;
const GUIDE_OPACITY: f32 = 0.45;

const FINE_STEP: f32 = 0.25;
const COARSE_STEP: f32 = 0.5;
const FINE_STEP_MAX_RANGE: f32 = 0.5;

#[derive(Clone, Copy)]
pub struct SpeedScale {
    min: f32,
    max: f32,
    step: f32,
}

impl SpeedScale {
    pub fn fitting(speeds: impl Iterator<Item = f32>) -> Self {
        let (lowest, highest) = speeds.fold((f32::MAX, f32::MIN), |(lowest, highest), speed| {
            (lowest.min(speed), highest.max(speed))
        });
        let step = if highest - lowest <= FINE_STEP_MAX_RANGE {
            FINE_STEP
        } else {
            COARSE_STEP
        };
        let min = (lowest / step).floor() * step;
        let max = (highest / step).ceil() * step;

        if lowest > highest {
            return Self {
                min: 0.0,
                max: step,
                step,
            };
        }

        Self {
            min,
            max: max.max(min + step),
            step,
        }
    }

    fn ticks(&self) -> Vec<f32> {
        let count = ((self.max - self.min) / self.step).round() as usize;

        (0..=count)
            .map(|i| self.min + self.step * i as f32)
            .collect()
    }

    fn ratio(&self, speed: f32) -> f32 {
        ((speed - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }
}

struct Series {
    color: u32,
    speeds: Vec<f32>,
}

#[derive(IntoElement)]
pub struct SpeedChart {
    surface: Surface,
    entries: Vec<ComboEntry>,
    marked_coins: [u32; 2],
    scale: SpeedScale,
}

impl SpeedChart {
    pub fn new(
        surface: Surface,
        entries: Vec<ComboEntry>,
        marked_coins: [u32; 2],
        scale: SpeedScale,
    ) -> Self {
        Self {
            surface,
            entries,
            marked_coins,
            scale,
        }
    }

    fn description(&self) -> String {
        let ranges: Vec<String> = self
            .entries
            .iter()
            .map(|entry| {
                format!(
                    "combo {} {:.2} to {:.2}",
                    entry.tag.letter(),
                    self.surface.speed(&entry.combo, 0),
                    self.surface.speed(&entry.combo, MAX_COINS)
                )
            })
            .collect();

        format!(
            "{} speed from 0 to {MAX_COINS} coins: {}",
            self.surface.name(),
            ranges.join(", ")
        )
    }

    fn render_speed_axis(&self) -> Div {
        div()
            .w(px(Y_AXIS_WIDTH))
            .h(px(CHART_HEIGHT))
            .flex_none()
            .flex()
            .flex_col()
            .justify_between()
            .children(self.scale.ticks().into_iter().rev().map(|speed| {
                div()
                    .h(px(PLOT_INSET * 2.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(format!("{speed:.2}"))
            }))
    }

    fn render_coin_axis(&self) -> Div {
        div()
            .pl(px(Y_AXIS_WIDTH + AXIS_GAP))
            .flex()
            .justify_between()
            .children((0..=MAX_COINS).map(|coins| {
                div()
                    .w(px(PLOT_INSET * 2.0))
                    .flex()
                    .justify_center()
                    .when(self.marked_coins.contains(&coins), |label| {
                        label
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                    })
                    .child(coins.to_string())
            }))
    }
}

impl RenderOnce for SpeedChart {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let surface = self.surface;
        let scale = self.scale;
        let marked_coins = self.marked_coins;
        let series: Vec<Series> = self
            .entries
            .iter()
            .map(|entry| Series {
                color: tag_color(entry.tag),
                speeds: (0..=MAX_COINS)
                    .map(|coins| surface.speed(&entry.combo, coins))
                    .collect(),
            })
            .collect();

        div()
            .id(("speed-chart", surface as usize))
            .role(Role::Image)
            .aria_label(self.description())
            .flex()
            .flex_col()
            .text_size(px(AXIS_TEXT_SIZE))
            .text_color(rgb(theme::TEXT_MUTED))
            .child(
                div()
                    .flex()
                    .gap(px(AXIS_GAP))
                    .child(self.render_speed_axis())
                    .child(
                        canvas(
                            |_bounds, _window, _cx| (),
                            move |bounds, (), window, _cx| {
                                let plot = bounds.inset(px(PLOT_INSET));

                                paint_grid(plot, scale, marked_coins, window);
                                for line in &series {
                                    paint_series(plot, scale, line, marked_coins, window);
                                }
                            },
                        )
                        .flex_1()
                        .h(px(CHART_HEIGHT)),
                    ),
            )
            .child(self.render_coin_axis())
    }
}

fn coin_x(plot: Bounds<Pixels>, coins: u32) -> Pixels {
    plot.origin.x + plot.size.width * (coins as f32 / MAX_COINS as f32)
}

fn speed_y(plot: Bounds<Pixels>, scale: SpeedScale, speed: f32) -> Pixels {
    plot.origin.y + plot.size.height * (1.0 - scale.ratio(speed))
}

fn paint_grid(
    plot: Bounds<Pixels>,
    scale: SpeedScale,
    marked_coins: [u32; 2],
    window: &mut Window,
) {
    for speed in scale.ticks() {
        let origin = point(plot.origin.x, speed_y(plot, scale, speed));

        window.paint_quad(fill(
            Bounds::new(origin, size(plot.size.width, px(1.0))),
            rgb(theme::BORDER),
        ));
    }
    for coins in marked_coins {
        let origin = point(coin_x(plot, coins), plot.origin.y);

        window.paint_quad(fill(
            Bounds::new(origin, size(px(1.0), plot.size.height)),
            rgb(theme::TEXT_MUTED).opacity(GUIDE_OPACITY),
        ));
    }
}

fn paint_series(
    plot: Bounds<Pixels>,
    scale: SpeedScale,
    series: &Series,
    marked_coins: [u32; 2],
    window: &mut Window,
) {
    let mut builder = PathBuilder::stroke(px(LINE_WIDTH));

    for (coins, speed) in (0..).zip(&series.speeds) {
        let position = point(coin_x(plot, coins), speed_y(plot, scale, *speed));

        if coins == 0 {
            builder.move_to(position);
        } else {
            builder.line_to(position);
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(series.color));
    }

    for coins in marked_coins {
        let Some(speed) = series.speeds.get(coins as usize) else {
            continue;
        };
        let center = point(coin_x(plot, coins), speed_y(plot, scale, *speed));

        paint_dot(center, MARKER_RING_SIZE, theme::SURFACE, window);
        paint_dot(center, MARKER_SIZE, series.color, window);
    }
}

fn paint_dot(center: gpui::Point<Pixels>, diameter: f32, color: u32, window: &mut Window) {
    let bounds = Bounds::centered_at(center, size(px(diameter), px(diameter)));

    window.paint_quad(fill(bounds, rgb(color)).corner_radii(px(diameter / 2.0)));
}
