use std::collections::btree_map::Entry::Occupied;

use rusty_web_mxl::layout::{self, LayoutConfig, layout_score, layout_score_with_config, pitch_to_y};
use rusty_web_mxl::model::{Clef, Duration, KeySignature, Measure, Note, NoteValue, Pitch, Score, Step, TimeSignature};
use rusty_web_mxl::musicxml::measure_parser;

fn make_note(step: Step, octave: u8) -> Note {
    Note {pitch: Pitch {step, octave, alter: 0}, duration: Duration {value: NoteValue::Quarter, dots: 0}, tie_start: false, tie_stop: false}
}

fn make_score(measure_count: usize, notes_per_measure: usize) -> Score {
    Score {
        title: None, clef: Clef::Treble,
        key_signature: KeySignature { fifths: 0 },
        time_signature: TimeSignature { beats: 4, beat_type: 4 },
        measures: (0..measure_count).map(|i| Measure {
        number: i + 1,
        notes: (0..notes_per_measure).map(|_| make_note(Step::C, 4)).collect(),
        repeat_start:false,
        repeat_end: false
    }).collect(),
    }
}

#[test]
fn empty_score_produces_no_pages() {
    assert!(layout_score(&make_score(0, 0)).pages.is_empty());
}

#[test]
fn every_measure_is_positioned_once_in_order() {
    let score = make_score(100, 4);
    let layout = layout_score(&score);
    let indices: Vec<_> = layout.pages.iter().flat_map(|p| &p.systems).flat_map(|s| &s.measures).map(|m| m.measure_index).collect();
    assert_eq!(indices, (0..100).collect::<Vec<_>>());
    assert!(layout.pages.len() > 1);
}

#[test]
fn paginates_and_keeps_systems_inside_pages() {
    let cfg = LayoutConfig::default();
    let layout = layout_score(&make_score(100, 4));
    for (p, page) in layout.pages.iter().enumerate() {
        assert_eq!(page.page_number, p + 1);
        assert!(!page.systems.is_empty());
        for (s, sys) in page.systems.iter().enumerate() {
            assert!(sys.staff_y >= cfg.margin_top);
            assert!(sys.staff_y + 4.0 * cfg.staff_line_spacing <= cfg.page_height - cfg.margin_bottom);
            assert!(sys.x + sys.width <= cfg.page_width - cfg.margin_right + 0.01);
            for measure in &sys.measures {
                assert_eq!((measure.page_index, measure.system_index), (p, s));
                assert_eq!(measure.staff_y, sys.staff_y);
            }
        }
    }
}

#[test]
fn measures_and_notes_do_not_overlap_within_system() {
    let layout = layout_score(&make_score(20,4));
    for sys in layout.pages.iter().flat_map(|p| &p.systems) {
        for pair in sys.measures.windows(2) {
            assert!((pair[0].barline_x() - pair[1].x).abs() < 0.01);
        }
        for m in &sys.measures {
            assert_eq!(m.notes.len(), 4);
            for pair in m.notes.windows(2) {
                assert!(pair[0].x < pair[1].x);
            }
            assert!(m.notes.iter().all(|n| n.x > m.x && n.x < m.barline_x()));
        }
    }
}

#[test]
fn treble_pitch_coordinates_are_correct() {
    let y = 100.0;
    let c4 = Pitch {step: Step::C, octave: 4, alter: 0};
    let e4 = Pitch {step: Step::E, octave: 4, alter: 0};
    let b4 = Pitch {step: Step::B, octave: 4, alter: 0};
    let f5 = Pitch {step: Step::F, octave: 5, alter: 0};
    assert_eq!(pitch_to_y(&f5, y, 10.0), 100.0);
    assert_eq!(pitch_to_y(&b4, y, 10.0), 120.0);
    assert_eq!(pitch_to_y(&e4, y, 10.0), 140.0);
    assert_eq!(pitch_to_y(&c4, y, 10.0), 150.0);
}

#[test]
fn notes_have_distinct_vertical_positions() {
    let mut score = make_score(1, 0);
    score.measures[0].notes = vec![make_note(Step::C, 4), make_note(Step::E, 4), make_note(Step::G, 4)];
    let layout = layout_score(&score);
    let notes = &layout.pages[0].systems[0].measures[0].notes;
    assert!(notes[0].y > notes[1].y && notes[1].y > notes[2].y);
}

#[test]
fn invalid_config_is_rejected() {
    let mut cfg = LayoutConfig::default();
    cfg.page_width = 100.0;
    assert!(layout_score_with_config(&make_score(1, 4), cfg).is_err());
}

#[test]
fn empty_measures_still_get_width() {
    let layout = layout_score(&make_score(8, 0));
    for m in layout.pages.iter().flat_map(|p| &p.systems).flat_map(|s| &s.measures) {
        assert!(m.width >= LayoutConfig::default().min_measure_width);
        assert!(m.notes.is_empty());
    }
}