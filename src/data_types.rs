use std::collections::BTreeMap;

pub type SignalValue = Vec<f64>;

#[derive(Default, Debug)]
pub struct SignalData {
    pub components: usize,
    pub samples: Vec<Option<SignalValue>>,
}

#[derive(Default, Debug)]
pub struct ServosValue {
    pub left_servo: i32,
    pub right_servo: i32,
    pub rear_servo: i32,
    pub tail_servo: i32,
    pub eng_servo: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum ServoChannel {
    Left,
    Right,
    Rear,
    Tail,
    Engine,
}

impl ServoChannel {
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Right,
        Self::Rear,
        Self::Tail,
        Self::Engine,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "left_servo",
            Self::Right => "right_servo",
            Self::Rear => "rear_servo",
            Self::Tail => "tail_servo",
            Self::Engine => "eng_servo",
        }
    }

    pub fn value(self, servos: &ServosValue) -> i32 {
        match self {
            Self::Left => servos.left_servo,
            Self::Right => servos.right_servo,
            Self::Rear => servos.rear_servo,
            Self::Tail => servos.tail_servo,
            Self::Engine => servos.eng_servo,
        }
    }
}

#[derive(Default, Debug)]
pub struct Recording {
    pub signals: BTreeMap<String, SignalData>,
    pub servos: Vec<Option<ServosValue>>,
    pub step_count: usize,
}
