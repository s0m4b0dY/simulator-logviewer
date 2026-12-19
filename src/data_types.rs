use std::collections::BTreeMap;

pub type SignalValue = Vec<f64>;

pub mod rows {
    #[derive(Default, Debug)]
    pub struct SignalData {
        pub components: u16,
        pub samples: Vec<Option<super::SignalValue>>,
    }
}

#[derive(Default, Debug)]
pub struct ServosValue {
    pub left_servo: i32,
    pub right_servo: i32,
    pub rear_servo: i32,
    pub tail_servo: i32,
    pub eng_servo: i32,
}

#[derive(Default, Debug)]
pub struct Recording {
    pub signals: BTreeMap<String, rows::SignalData>,
    pub servos: Vec<Option<ServosValue>>,
    pub step_count: usize,
}
