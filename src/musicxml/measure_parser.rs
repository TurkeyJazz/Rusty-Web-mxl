use crate::model::*;

pub fn new_measure(number: usize) -> Measure {
    Measure { number, notes: Vec::new(), repeat_start: false, repeat_end: false }
}