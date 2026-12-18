use std::{collections::BTreeMap, io, println};

use crate::data_types::{ServosValue, SignalValue, rows::SignalData};

use super::parser::SimulatorLogParser;

#[derive(Default, Debug)]
struct StepStruct {
    signals: BTreeMap<String, Option<SignalValue>>,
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
            recording.step_count += 1;
            recording.servos.push(next_block.servos);
            next_block.signals.into_iter().for_each(|e| {
                recording
                    .signals
                    .entry(e.0)
                    .or_insert(SignalData::default())
                    .samples
                    .push(e.1)
            });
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

    fn parse_block_line(
        &mut self,
        step_struct: &mut StepStruct,
        buffer: &str,
    ) -> Result<(), String> {
        /*
        [2026-12-17 14:10:15.989] [debug] [thread 293749] [: ] stabilizer_pitch_get_setpoint: 0.000000
        [2026-12-17 14:10:15.989] [debug] [thread 293749] [: ] manual 1 - left_servo: 653, right_servo: 347, rear_servo: 653, tail_servo: 0, eng_servo: 0
        */

        fn parse_key_value(key_value: &str) -> Result<(&str, f64), String> {
            let (key, value) = key_value.split_once(":").ok_or_else(|| "The : not found")?;
            let numeric_value = value
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("Failed to parse numeric value: {}", value))?;

            Ok((key, numeric_value))
        }

        println!("Got line {}", buffer);
        let unprefixed_it = buffer.trim().splitn(2, "[: ] ");
        if unprefixed_it.clone().count() != 2 {
            return Err("Like skipped because no splitter found".to_owned());
        }

        let unprefixed = unprefixed_it.last().unwrap();

        let comma_splitted = unprefixed.split(",");
        let comma_count = unprefixed.chars().filter(|c| *c == ',').count();

        println!("comma_count {}", comma_count);

        if comma_count == 0 {
            let (key, value) = parse_key_value(unprefixed)?;
            step_struct
                .signals
                .entry(key.to_owned())
                .or_insert(Some(vec![value]));
        } else if comma_count == 2 {
            if let Some((key, vec_components_str)) = unprefixed.split_once(":") {
                let mut components: Vec<Option<f64>> = vec![None; 3];

                let mut values_it = vec_components_str.split(",");

                for i in 0..components.len() {
                    if let Some(value) = values_it.next() {
                        if let Ok(component) = value.parse::<f64>() {
                            components[i] = Some(component);
                        }
                    } else {
                        println!("Vector exhausted to early: {}", vec_components_str);
                    }
                }

                if components.iter().any(Option::is_none) {
                    return Err("Not all vector components were found".to_owned());
                }

                step_struct
                    .signals
                    .entry(key.to_owned())
                    .or_insert(Some(components.iter().map(|v| v.unwrap()).collect()));
            }
        } else if comma_count == 4 {
            let mut servos = unprefixed.split(",");

            // "manual 0 - left_servo: 0"
            let left_servo_str = servos
                .next()
                .ok_or_else(|| "Not found the left_servo part".to_owned())?;
            let (_, right_part) = left_servo_str.split_once("- ").ok_or_else(|| format!(
                "Havent found the - symbol in the {}",
                left_servo_str
            ))?;
            println!("right_part: {}", right_part); // TODO: finish servos parsing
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
