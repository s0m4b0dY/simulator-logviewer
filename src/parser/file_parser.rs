use std::{collections::BTreeMap, io, println};

use crate::data_types::{ServosValue, SignalValue, rows::SignalData};

use super::parser::SimulatorLogParser;

#[derive(Default, Debug)]
struct StepStruct {
    signals: BTreeMap<String, SignalValue>,
    servos: Option<ServosValue>,
}

pub struct SimulatorFileLogParser {}

impl SimulatorLogParser for SimulatorFileLogParser {
    fn parse<T: std::io::prelude::BufRead>(
        &mut self,
        reader: &mut T,
    ) -> std::io::Result<crate::data_types::Recording> {
        let mut recording = crate::data_types::Recording::default();

        while let Some(next_block) = self.parse_next_block(reader)? {
            println!("Parsed another step struct {:#?}", next_block);
            Self::merge_new_step_block(&mut recording, next_block);
        }

        Ok(recording)
    }
}

enum SkipResult {
    EOF,
    NEWSTEP,
}

impl SimulatorFileLogParser {
    pub fn new() -> Self {
        Self {}
    }

    fn merge_new_step_block(recording: &mut crate::data_types::Recording, next_block: StepStruct) {
        recording.servos.push(next_block.servos);
        let step_count = recording.step_count;

        let make_empty_signal_data = move |components_count: u16| {
            let mut signal_data = SignalData::default();
            signal_data.samples.resize(step_count, None);
            signal_data.components = components_count;
            signal_data
        };

        next_block.signals.into_iter().for_each(|e| {
            recording
                .signals
                .entry(e.0)
                .or_insert(make_empty_signal_data(e.1.len() as u16))
                .samples
                .push(Some(e.1))
        });

        let prev_step_count = recording.step_count;

        recording.step_count += 1;

        recording
            .signals
            .iter_mut()
            .filter(|v| v.1.samples.len() == prev_step_count)
            .for_each(|v| v.1.samples.resize(recording.step_count, None));
    }

    fn parse_next_block<T: std::io::prelude::BufRead>(
        &mut self,
        reader: &mut T,
    ) -> std::io::Result<Option<StepStruct>> {
        println!("Parsing next block");
        match self.skip_until_eof_or_new_step(reader)? {
            SkipResult::EOF => return Ok(None),
            SkipResult::NEWSTEP => {
                return Ok(self.parse_until_step_end(reader)?);
            }
        }
    }

    fn parse_until_step_end<T: std::io::prelude::BufRead>(
        &mut self,
        reader: &mut T,
    ) -> io::Result<Option<StepStruct>> {
        let mut buffer = String::with_capacity(256);
        let mut step_struct = StepStruct::default();

        while reader.read_line(&mut buffer)? != 0 {
            if buffer.trim_end().ends_with("END STEP") {
                return Ok(Some(step_struct));
            }

            self.parse_block_line(&mut step_struct, &buffer);
            buffer.clear();
        }

        Ok(None)
    }

    fn parse_key_value<T: std::str::FromStr>(key_value: &str) -> Result<(&str, T), String> {
        let (key, value) = key_value.split_once(":").ok_or_else(|| "The : not found")?;
        let numeric_value = value
            .trim()
            .parse::<T>()
            .map_err(|_| format!("Failed to parse numeric value: {}", value))?;

        Ok((key, numeric_value))
    }

    fn parse_vector(vector: &str) -> Result<(&str, Vec<f64>), String> {
        let (key, vec_components_str) = vector.split_once(":").ok_or("Separator : not found")?;

        let mut components: Vec<f64> = vec![0.0; 3];

        let components_str: Vec<&str> = vec_components_str.split(",").collect();

        if components_str.len() != 3 {
            return Err("Vector has not enough components".to_owned());
        }

        for (i, &current_component) in components_str.iter().enumerate() {
            components[i] = current_component
                .trim()
                .parse::<f64>()
                .map_err(|_| "Failed to parse the number in vector component".to_owned())?;
        }

        Ok((key, components))
    }

    fn parse_servos(line: &str) -> Result<ServosValue, String> {
        let mut servos = ServosValue::default();
        let servos_components_str: Vec<&str> = line.split(",").collect(); // [manual 1 - left_servo: 653, right_servo: 347, rear_servo: 653, tail_servo: 0, eng_servo: 0]

        if servos_components_str.len() != 5 {
            return Err("Not enough components for the servo".to_owned());
        }

        let left_servo_key_value_str = servos_components_str[0] // left_servo: 653
            .split_once("-")
            .ok_or("Not found - in the left_servo part")?
            .1
            .trim();

        (_, servos.left_servo) = Self::parse_key_value::<i32>(left_servo_key_value_str)?;
        (_, servos.right_servo) = Self::parse_key_value::<i32>(servos_components_str[1].trim())?;
        (_, servos.rear_servo) = Self::parse_key_value::<i32>(servos_components_str[2].trim())?;
        (_, servos.tail_servo) = Self::parse_key_value::<i32>(servos_components_str[3].trim())?;
        (_, servos.eng_servo) = Self::parse_key_value::<i32>(servos_components_str[4].trim())?;

        Ok(servos)
    }

    fn parse_block_line(
        &mut self,
        step_struct: &mut StepStruct,
        buffer: &str,
    ) -> Result<(), String> {
        /*
        [2026-12-17 14:10:15.989] [debug] [thread 293749] [: ] stabilizer_pitch_get_setpoint: 0.000000
        [2026-12-17 14:10:15.989] [debug] [thread 293749] [: ] manual 1 - left_servo: 653, right_servo: 347, rear_servo: 653, tail_servo: 0, eng_servo: 0
        */

        println!("Got line {}", buffer);
        let (_, unprefixed) = buffer
            .trim()
            .split_once("[: ] ")
            .ok_or("Havent found the [: ] part")?;

        let comma_count = unprefixed.chars().filter(|c| *c == ',').count();

        println!("comma_count {}", comma_count);

        if comma_count == 0 {
            let (key, value) = Self::parse_key_value::<f64>(unprefixed)?;
            step_struct
                .signals
                .entry(key.to_owned())
                .or_insert(vec![value]);
        } else if comma_count == 2 {
            let (key, value) = Self::parse_vector(unprefixed)?;
            step_struct
                .signals
                .entry(key.to_owned())
                .or_insert(value);
        } else if comma_count == 4 {
            step_struct.servos = Some(Self::parse_servos(unprefixed)?);
        };

        Ok(())
    }

    fn skip_until_eof_or_new_step<T: std::io::prelude::BufRead>(
        &mut self,
        reader: &mut T,
    ) -> std::io::Result<SkipResult> {
        let mut buffer = String::new();
        while reader.read_line(&mut buffer)? != 0 {
            if buffer.trim_end().ends_with("BEGIN STEP") {
                println!("Found begin step: {}", buffer);
                return Ok(SkipResult::NEWSTEP);
            }

            buffer.clear();
        }

        Ok(SkipResult::EOF)
    }
}
