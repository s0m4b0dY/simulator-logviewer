use std::ops::Range;

use eframe::egui::{self, Color32, RichText};
use egui_plot::{HoverPosition, Line, Plot, PlotUi, Points};

use crate::data_types::{ServoChannel, ServosValue, SignalData};

const COLORS: [Color32; 5] = [
    Color32::from_rgb(79, 156, 239),
    Color32::from_rgb(240, 156, 72),
    Color32::from_rgb(91, 187, 131),
    Color32::from_rgb(218, 112, 172),
    Color32::from_rgb(160, 140, 235),
];

fn color(index: usize) -> Color32 {
    COLORS[index % COLORS.len()]
}

pub fn draw_signal(
    ui: &mut egui::Ui,
    name: &str,
    signal: &SignalData,
    visible: &mut [bool],
    range: Range<usize>,
) {
    debug_assert_eq!(signal.components, visible.len());

    ui.push_id(("signal", name), |ui| {
        ui.heading(name);
        ui.horizontal_wrapped(|ui| {
            if signal.components == 1 {
                ui.label(RichText::new(component_name(0, 1)).color(color(0)));
            } else {
                for (component, enabled) in visible.iter_mut().enumerate() {
                    ui.checkbox(
                        enabled,
                        RichText::new(component_name(component, signal.components))
                            .color(color(component)),
                    );
                }
            }
        });

        if visible.iter().all(|&enabled| !enabled) {
            ui.label("Выберите хотя бы один компонент");
            return;
        }

        draw_plot(ui, |plot_ui| {
            for (component, &enabled) in visible.iter().enumerate() {
                if !enabled {
                    continue;
                }

                let series_name = if signal.components == 1 {
                    name.to_owned()
                } else {
                    format!("{name}[{component}]")
                };
                draw_series(
                    plot_ui,
                    &series_name,
                    color(component),
                    range.clone().map(|index| {
                        signal
                            .samples
                            .get(index)?
                            .as_ref()?
                            .get(component)
                            .copied()
                            .filter(|value| value.is_finite())
                            .map(|value| [(index + 1) as f64, value])
                    }),
                );
            }
        });
    });
}

fn component_name(component: usize, total: usize) -> String {
    if total == 1 {
        "Значение".to_owned()
    } else {
        format!("[{component}]")
    }
}

pub fn draw_servos(
    ui: &mut egui::Ui,
    samples: &[Option<ServosValue>],
    visible: &mut [bool; 5],
    range: Range<usize>,
) {
    ui.push_id("servos", |ui| {
        ui.heading("Сервоприводы");

        ui.horizontal_wrapped(|ui| {
            for (index, channel) in ServoChannel::ALL.into_iter().enumerate() {
                ui.checkbox(
                    &mut visible[index],
                    RichText::new(channel.name()).color(color(index)),
                );
            }
        });

        if visible.iter().all(|&enabled| !enabled) {
            ui.label("Выберите хотя бы один сервопривод");
            return;
        }

        draw_plot(ui, |plot_ui| {
            for (index, channel) in ServoChannel::ALL.into_iter().enumerate() {
                if visible[index] {
                    draw_series(
                        plot_ui,
                        channel.name(),
                        color(index),
                        range.clone().map(|step| {
                            let sample = samples.get(step)?.as_ref()?;
                            Some([(step + 1) as f64, channel.value(sample) as f64])
                        }),
                    );
                }
            }
        });
    });
}

fn draw_plot(
    ui: &mut egui::Ui,
    draw: impl FnOnce(&mut PlotUi<'_>),
) {
    // All graphs share the same horizontal step window. Only their Y scales
    // are determined from the visible data. The timeline is the navigation UI.
    Plot::new("chart")
        .height(250.0)
        .link_cursor(egui::Id::unique("recording_step_cursor"), [true, false])
        .label_formatter(|pos| match pos {
            HoverPosition::NearDataPoint {
                plot_name,
                position,
                ..
            } => Some(format!(
                "{}\nШаг: {:.0}\nЗначение: {:.6e}",
                plot_name, position.x, position.y
            )),
            _ => None,
        })
        .show(ui, |plot_ui| {
            draw(plot_ui);
        });
    ui.add_space(12.0);
}

/// Missing/non-finite values split a series into independent line segments.
/// They must not be interpreted as zero or connected across the gap.
fn draw_series(
    plot_ui: &mut PlotUi<'_>,
    name: &str,
    color: Color32,
    samples: impl Iterator<Item = Option<[f64; 2]>>,
) {
    let mut segment = Vec::new();

    for point in samples {
        match point {
            Some(point) => segment.push(point),
            None => flush_segment(plot_ui, name, color, &mut segment),
        }
    }

    flush_segment(plot_ui, name, color, &mut segment);
}

fn flush_segment(
    plot_ui: &mut PlotUi<'_>,
    name: &str,
    color: Color32,
    segment: &mut Vec<[f64; 2]>,
) {
    if segment.is_empty() {
        return;
    }

    let id = egui::Id::unique((name, segment[0][0] as usize));
    let points = std::mem::take(segment);

    if points.len() == 1 {
        plot_ui.points(Points::new(name, points).id(id).color(color).radius(3.0));
    } else {
        plot_ui.line(Line::new(name, points).id(id).color(color).width(1.7));
    }
}
