use std::io::{self, BufRead};

use crate::data_types::Recording;

pub trait SimulatorLogParser {
    fn parse<T: BufRead>(&mut self, reader: &mut T) -> io::Result<Recording>;
}
