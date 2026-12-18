use std::io::BufRead;
use std::io;

use crate::data_types::Recording;

pub trait SimulatorLogParser {
  fn parse<T: BufRead>(&mut self, reader: &mut T) -> io::Result<Recording>;
}
