use crate::model::*;

pub fn parse_step(step: &str) -> Step {
    match step {
        "C" => Step::C,
        "D" => Step::D,
        "E" => Step::E,
        "F" => Step::F,
        "G" => Step::G,
        "A" => Step::A,
        "B" => Step::B,

        _ => Step::C
    }
}

pub fn build_pitch(step: &str, octave: u8, alter: i8)  -> Pitch {
    Pitch { step: parse_step(step), octave, alter }
}

pub fn build_note(pitch: Pitch) -> Note {
    Note {
        pitch,
        duration: Duration {
            value: NoteValue::Quarter,
            dots: 0,
        },

        tie_start: false,
        tie_stop: false
    }
}