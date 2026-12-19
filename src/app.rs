use std::{
    io,
    path::{Path, PathBuf},
};

use eframe::egui::{self, Color32};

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

                // Rest of your UI goes here
            });
        ui.visuals_mut().override_text_color = None;

        egui::CentralPanel::default().show(ui, |ui| {
            egui::Panel::left("").show(ui, |ui| {
                self.signals_list.draw(ui);
            });
        });
        // ...filepath
        // egui::Panel::top("top_panel").show(ui, |ui| {
        //     egui::Panel::left("left_side").show(ui, |ui| {
        //         ui.label("LOGVIEW");
        //     });
        // });
        // egui::CentralPanel::default().show(ui, |ui| {
        //     ui.heading("Hello, my G!");
        // });
    }
}

impl AppState {
    pub fn new(recording: Recording, file_path: PathBuf) -> Self {
        let signals = recording.signals.keys().map(String::to_owned).collect();

        return Self {
            recording,
            file_path,
            signals_list: SelectableList::new(signals, 2),
        };
    }
}
