use std::{fs::File, io::{self, BufReader}, path::Path};

use crate::parser::parser::SimulatorLogParser;

mod data_types;
mod parser;

fn main() -> io::Result<()> {
    let mut recs = parser::file_parser::SimulatorFileLogParser::new();

    let file = "/home/hryapusek/work/rust/simulator-logviewer/testlog.txt";

    let mut reader = BufReader::new(File::open(file)?);

    if let Ok(rec) = recs.parse(&mut reader) {
        println!("rec: {:#?}", rec);
        println!("rec.step_count: {}", rec.step_count);
    } else {
        println!("Nope, parse failed",);
    }

    Ok(())
}
