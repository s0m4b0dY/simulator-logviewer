use std::{
    io,
    path::{Path, PathBuf},
};

use eframe::egui::{self, Color32};
use egui_plot::{Legend, Line, Plot, PlotPoints};

use crate::{data_types::Recording, ui::list::SelectableList};

pub(crate) enum AppEvent {
    Quit,
    Render,
    InputError(io::Error),
}

pub struct AppState {
    recording: Recording,
    file_path: PathBuf,
    signals_list: SelectableList,
    slider_step_value: i32,
    step_width: i32,
}

impl eframe::App for AppState {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.visuals_mut().override_text_color = Some(Color32::WHITE);
        egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::same(16)) // 16px margin on all 4 sides
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("LOGVIEW").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(name) = self.file_path.file_name().and_then(|n| n.to_str()) {
                            egui::Panel::right("").show(ui, |ui| {
                                ui.label(name);
                            });
                        }
                    });
                });
            });
        ui.visuals_mut().override_text_color = None;

        egui::CentralPanel::default().show(ui, |ui| {
            egui::Panel::left("side_pannel").show(ui, |ui| {
                ui.heading("Список сигналов");
                self.signals_list.draw(ui);
            });

            self.draw_graph_panel(ui);
        });
    }
}

impl AppState {
    pub fn new(recording: Recording, file_path: PathBuf) -> Self {
        let signals = recording.signals.keys().map(String::to_owned).collect();

        return Self {
            recording,
            file_path,
            signals_list: SelectableList::new(signals, 2),
            slider_step_value: 0,
            step_width: 10,
        };
    }

    fn draw_graph_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Количество шагов:");
                ui.add(
                    egui::DragValue::new(&mut self.step_width)
                        .range(10..=self.recording.step_count.max(10))
                        .speed(1.0),
                );
                ui.add_space(50.0);

                // Account for the slider's numeric value box + spacing so the track fills the rest
                let value_box_width = ui.spacing().interact_size.x + ui.spacing().item_spacing.x;
                ui.spacing_mut().slider_width = (ui.available_width() - value_box_width).max(20.0) - 100.0;

                ui.add(egui::Slider::new(
                    &mut self.slider_step_value,
                    1..=self.recording.step_count as i32,
                ).text("Текущий шаг"));
            });

            for signal_name in self.signals_list.selected_items() {
                let signal_data = self.recording.signals.get(&signal_name).unwrap();
                let mut lines = Vec::new();

                for component_idx in 0..signal_data.components as usize {
                    // 1. Prepare data points ([x, y] pairs as f64)
                    let left = self.slider_step_value as usize;
                    let range = left..=self.recording.step_count.min(left + self.step_width as usize);
                    let signal_points: PlotPoints = range
                        .map(|step| {
                            let signal_step_value =
                                signal_data.samples.get(step - 1).unwrap().as_ref();
                            if signal_step_value.is_none() {
                                return [step as f64, 0.0];
                            }

                            [step as f64, signal_step_value.unwrap()[component_idx]]
                        })
                        .collect();

                    let line =
                        Line::new(format!("{}[{}]", signal_name, component_idx), signal_points)
                            .color(egui::Color32::LIGHT_BLUE)
                            .width(2.0);

                    lines.push(line);
                }

                Plot::new(signal_name)
                    .view_aspect(2.0) // Width-to-height ratio
                    .legend(Legend::default()) // Show legend box
                    .label_formatter(|pos| match pos {
                        egui_plot::HoverPosition::NearDataPoint {
                            plot_name,
                            position,
                            ..
                        } => Some(format!("{}: {}: {:.4}", plot_name, position.x, position.y)),
                        _ => None, // Hides the label when hovering over empty space
                    })
                    .show(ui, |plot_ui| {
                        lines.into_iter().for_each(|v| plot_ui.line(v));
                    });
            }
        });
    }
}
