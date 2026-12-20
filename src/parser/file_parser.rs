use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};

use crate::data_types::{Recording, ServosValue, SignalData, SignalValue};

use super::parser::SimulatorLogParser;

#[derive(Default)]
struct StepBlock {
    signals: BTreeMap<String, SignalValue>,
    servos: Option<ServosValue>,
}

#[derive(Default)]
pub struct SimulatorFileLogParser;

impl SimulatorLogParser for SimulatorFileLogParser {
    fn parse<T: BufRead>(&mut self, reader: &mut T) -> io::Result<Recording> {
        let mut recording = Recording::default();
        let mut block: Option<StepBlock> = None;
        let mut buffer = String::with_capacity(256);

        // Only complete BEGIN/END blocks become samples. A new BEGIN also
        // lets us recover from a preceding block whose END marker was lost.
        while reader.read_line(&mut buffer)? != 0 {
            if let Some(message) = Self::message(&buffer) {
                match message {
                    "BEGIN STEP" => block = Some(StepBlock::default()),
                    "END STEP" => {
                        if let Some(completed) = block.take() {
                            Self::merge_step(&mut recording, completed);
                        }
                    }
                    _ => {
                        if let Some(current) = &mut block {
                            Self::parse_block_line(current, message);
                        }
                    }
                }
            }

            buffer.clear();
        }

        Ok(recording)
    }
}

impl SimulatorFileLogParser {
    pub fn new() -> Self {
        Self
    }

    fn message(line: &str) -> Option<&str> {
        let (_, payload) = line.split_once("[: ]")?;
        Some(payload.trim())
    }

    fn merge_step(recording: &mut Recording, block: StepBlock) {
        let previous_count = recording.step_count;
        recording.servos.push(block.servos);

        for (name, value) in block.signals {
            // Lazy insertion is important: backfill only when a signal first
            // appears, rather than allocating a Vec on every existing entry.
            let signal = recording.signals.entry(name).or_insert_with(|| SignalData {
                components: 0,
                samples: vec![None; previous_count],
            });

            // Preserve all components even if their number changes mid-file.
            signal.components = signal.components.max(value.len());
            signal.samples.push(Some(value));
        }

        recording.step_count += 1;

        // Every series has exactly one optional sample per completed step.
        for signal in recording.signals.values_mut() {
            signal.samples.resize_with(recording.step_count, || None);
        }
    }

    fn parse_block_line(block: &mut StepBlock, message: &str) {
        if message.starts_with("manual ") {
            if let Some(servos) = Self::parse_servos(message) {
                block.servos = Some(servos);
            }
            return;
        }

        // Ordinary log messages are expected; a non-numeric payload is not
        // a fatal error. Supports scalars and comma-separated numeric vectors.
        let Some((key, raw_value)) = message.split_once(':') else {
            return;
        };
        let key = key.trim();
        if key.is_empty() {
            return;
        }
        let Ok(value) = raw_value
            .split(',')
            .map(|component| component.trim().parse::<f64>())
            .collect::<Result<Vec<_>, _>>()
        else {
            return;
        };

        // Keep the first occurrence of a signal within a simulation step,
        // as in the original parser.
        block.signals.entry(key.to_owned()).or_insert(value);
    }

    fn parse_servos(message: &str) -> Option<ServosValue> {
        let (_, values) = message.split_once(" - ")?;
        let mut left = None;
        let mut right = None;
        let mut rear = None;
        let mut tail = None;
        let mut engine = None;

        // Match actual keys rather than assuming a particular field order.
        for field in values.split(',') {
            let (key, value) = field.split_once(':')?;
            let value = value.trim().parse::<i32>().ok()?;
            let slot = match key.trim() {
                "left_servo" => &mut left,
                "right_servo" => &mut right,
                "rear_servo" => &mut rear,
                "tail_servo" => &mut tail,
                "eng_servo" => &mut engine,
                _ => return None,
            };
            if slot.replace(value).is_some() {
                return None;
            }
        }

        Some(ServosValue {
            left_servo: left?,
            right_servo: right?,
            rear_servo: rear?,
            tail_servo: tail?,
            eng_servo: engine?,
        })
    }
}
