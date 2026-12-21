use quick_xml::{
    events::Event,
    Reader
};

use crate::model::*;
use crate::musicxml::{
    attributes::*,
    measure_parser::*,
    note_parser::*
};

pub fn parse(xml: &str) -> Score {
    let mut reader= Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut title = None;
    let mut clef = Clef::Treble;
    let mut key = KeySignature {fifths: 0};
    let mut time = TimeSignature {beats: 4, beat_type: 4};
    let mut measures = Vec::new();
    let mut current_measure = new_measure(1);
    let mut measure_number = 1;
    let mut current_step = String::new();
    let mut current_octave = 4;
    let mut current_alter = 0;
    let mut current_note_value = NoteValue::Quarter;
    let mut current_dots: u8 = 0;
    let mut inside_note = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                match e.name().as_ref() {
                    b"movement-title" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            title = Some(String::from_utf8_lossy(t.as_ref()).to_string());
                        }
                    }

                    b"fifths" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            let value = String::from_utf8_lossy(t.as_ref()).parse().unwrap_or(0);
                            key = parse_key(value);
                        }
                    }

                    b"beats" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            let beats = String::from_utf8_lossy(t.as_ref()).parse().unwrap_or(4);
                            time.beats = beats;
                        }
                    }

                    b"beat-type" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            let beat_type = String::from_utf8_lossy(t.as_ref()).parse().unwrap_or(4);
                            time.beat_type = beat_type;
                        }
                    }

                    b"sign" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            let sign = String::from_utf8_lossy(t.as_ref());
                            clef = parse_clef(&sign);
                        }
                    }

                    b"step" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            current_step = String::from_utf8_lossy(t.as_ref()).to_string();
                        } 
                    }

                    b"octave" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            current_octave = String::from_utf8_lossy(t.as_ref()).parse().unwrap_or(4);
                        }
                    }

                    b"alter" => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            current_alter = String::from_utf8_lossy(t.as_ref()).parse().unwrap_or(0);
                        }
                    }

                    b"note" => {
                        inside_note = true;
                        current_note_value = NoteValue::Quarter;
                        current_dots = 0;
                        current_alter = 0;
                        current_step.clear();
                        current_octave = 4;
                    }

                    b"dot" if inside_note => {
                        current_dots = current_dots.saturating_add(1);
                    }

                    b"type" if inside_note => {
                        if let Ok(Event::Text(t)) = reader.read_event_into(&mut buf) {
                            let value = String::from_utf8_lossy(t.as_ref());

                            current_note_value = parse_note_value(&value);
                        }
                    }

                    _ => {}
                }
            }

            Ok (Event::End(ref e)) => {
                match e.name().as_ref() {
                    b"note" =>  {
                        let pitch = build_pitch(&current_step, current_octave, current_alter);
                        let duration = Duration {value: current_note_value.clone(), dots: current_dots};
                        let note = build_note(pitch, duration);

                        current_measure.notes.push(note);
                        inside_note = false;
                    }

                    b"measure" => {
                        measures.push(current_measure);
                        measure_number += 1;
                        current_measure = new_measure(measure_number);
                    }

                    _ => {}
                }
            }

            Ok(Event::Empty(ref e)) => {
                if inside_note && e.name().as_ref() == b"dot" {
                    current_dots = current_dots.saturating_add(1);
                }
            }

            Ok(Event::Eof) => {
                break;
            }

            Err(_) => {
                break;
            }

            _ => {}
        }

        buf.clear();
    }

    Score { title, clef, key_signature: key, time_signature: time, measures }
}