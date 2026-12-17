use super::parser::SimulatorLogParser;

struct SimulatorFileLogParser {
  recording: crate::data_types::Recording
}

impl SimulatorLogParser for SimulatorFileLogParser {
    fn parse<T: std::io::prelude::BufRead>(reader: T) -> std::io::Result<crate::data_types::Recording> {
        todo!()
    }
}
