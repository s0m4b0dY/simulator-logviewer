mod app;
mod data_types;
mod parser;
mod ui;

use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    str::FromStr,
};

use crate::parser::parser::SimulatorLogParser;

fn main() {
    let mut recs = parser::file_parser::SimulatorFileLogParser::new();

    let file_path =
        PathBuf::from_str("/home/hryapusek/work/rust/simulator-logviewer/log copy.txt").unwrap();

    let mut reader = BufReader::new(File::open(&file_path).unwrap());

    let rec = recs.parse(&mut reader).expect("Nope, parse failed");
    println!("rec: {:#?}", rec);
    println!("rec.step_count: {}", rec.step_count);

    let app = Box::new(app::AppState::new(rec, file_path));

    eframe::run_native(
        "LogViewer",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(app)),
    )
    .unwrap()
}
