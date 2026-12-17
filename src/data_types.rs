use std::collections::BTreeMap;

pub struct Signal {
    pub samples: Vec<Option<f64>>,
}

pub struct Servos {
    pub left_servo: i32,
    pub right_servo: i32,
    pub rear_servo: i32,
    pub tail_servo: i32,
    pub eng_servo: i32,
}

pub struct Recording {
    pub signals: BTreeMap<String, Signal>,
    pub servos: Vec<Option<Servos>>,
    pub step_count: usize,
}
