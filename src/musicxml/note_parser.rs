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

pub fn build_note(pitch: Pitch, duration: Duration) -> Note {
    Note {
        pitch,
        duration,
        tie_start: false,
        tie_stop: false
    }
}

pub fn parse_note_value(value: &str) -> NoteValue {
    match value.trim() {
        "whole" => NoteValue::Whole,
        "half" => NoteValue::Half,
        "quarter" => NoteValue::Quarter,
        "eighth" => NoteValue::Eighth,
        "16th" => NoteValue::Sixteenth,
        "32nd" => NoteValue::ThirtySecond,

        _ => NoteValue::Quarter
    }
}