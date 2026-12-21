use rusty_web_mxl::model::{Clef, Step};
use rusty_web_mxl::musicxml::parse;

// basic musicxml parsing

#[test]
fn test_parse_simple_score() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);

    assert_eq!(score.measures.len(), 1);
    assert_eq!(score.measures[0].notes.len(), 4);
}

// title parsing

#[test]
fn test_score_title() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);

    assert_eq!(score.title.as_deref(), Some("Parser Test"));
}

// note pitch parsing

#[test]
fn test_note_pitches() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);
    let notes = &score.measures[0].notes;

    assert_eq!(notes[0].pitch.step, Step::C);
    assert_eq!(notes[0].pitch.octave, 4);

    assert_eq!(notes[1].pitch.step, Step::E);
    assert_eq!(notes[1].pitch.octave, 4);

    assert_eq!(notes[2].pitch.step, Step::G);
    assert_eq!(notes[2].pitch.octave, 4);

    assert_eq!(notes[3].pitch.step, Step::C);
    assert_eq!(notes[3].pitch.octave, 5);
}

// time signature parsing

#[test]
fn test_time_signature() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);

    assert_eq!(score.time_signature.beats, 4);
    assert_eq!(score.time_signature.beat_type, 4);
}

// key signature parsing

#[test]
fn test_key_signature() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);

    assert_eq!(score.key_signature.fifths, 0);
}

// clef parsing

#[test]
fn test_clef() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);

    assert!(matches!(score.clef, Clef::Treble));
}

// measure number parsing

#[test]
fn test_measure_number() {
    let xml = include_str!("fixtures/simplemono.musicxml");
    let score = parse(xml);

    assert_eq!(score.measures[0].number, 1);
}