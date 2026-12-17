use std::io::BufRead;
use std::io;

use crate::data_types::Recording;


pub trait SimulatorLogParser {
  fn parse<T: BufRead>(reader: T) -> io::Result<Recording>;
}
