use crate::model::*;

pub fn parse_key(fifths: i8) -> KeySignature {
    KeySignature { fifths }
}

pub fn parse_time(beats: u8, beat_type: u8) -> TimeSignature {
    TimeSignature { beats, beat_type }
}

pub fn parse_clef(sign: &str) -> Clef {
    match sign {
        "F" => Clef::Bass,
        "C" => Clef::Alto,
        _ => Clef::Treble
    }
}