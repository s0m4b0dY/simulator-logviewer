#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod data_types;
mod parser;
mod ui;

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // Optional CLI argument also supports dropping a file onto the executable.
    let initial_path = std::env::args_os().nth(1).map(PathBuf::from);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "LogViewer",
        options,
        Box::new(move |cc| Ok(Box::new(app::AppState::new(&cc.egui_ctx, initial_path)))),
    )
}
