use quick_xml::events::Event;
use quick_xml::Reader;

use crate::model::*;

pub fn parse_musicxml(xml: &str) -> Score {
    let mut reader = Reader::from_str(xml);

    let mut buf = Vec::new();

    let mut measures = Vec::new();
    let mut current_measure = Measure {
        notes: Vec::new(),
    };

    let mut step = String::from("C");
    let mut octave = 4;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                match e.name().as_ref() {
                    b"step" => {
                        if let Ok(Event::Text(t)) =
                            reader.read_event_into(&mut buf)
                        {
                            step = String::from_utf8_lossy(t.as_ref()).to_string();
                        }
                    }

                    b"octave" => {
                        if let Ok(Event::Text(t)) =
                            reader.read_event_into(&mut buf)
                        {
                            octave = String::from_utf8_lossy(t.as_ref()).parse().unwrap_or(4);
                        }
                    }

                    _ => {}
                }
            }

            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"note" => {
                        current_measure.notes.push(
                            Note {
                                step: step.clone(),
                                octave,
                                duration: 1,
                            }
                        );
                    }

                    b"measure" => {
                        measures.push(
                            current_measure.clone()
                        );

                        current_measure.notes.clear();
                    }

                    _ => {}
                }
            }

            Ok(Event::Eof) => break,
            Err(_) => break,

            _ => {}
        }

        buf.clear();
    }

    Score { measures }
}