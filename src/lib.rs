mod model;
mod parser;
mod renderer;
mod player;

use std::string::FromUtf8Error;

use wasm_bindgen::prelude::*;

use parser::*;
use renderer::*;
use player::*;

#[wasm_bindgen]
pub struct MusicEngine {
    score: model::Score,
}

#[wasm_bindgen]
impl MusicEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(xml: &str) -> MusicEngine {
        console_error_panic_hook::set_once();

        MusicEngine { 
            score: parse_musicxml(xml),
        }
    }

    pub fn render_svg(
        &self
    ) -> String {
        render_svg(&self.score)
    }

    pub fn play(
        &self
    ) {
        for measure in &self.score.measures {
            for note in &measure.notes {
                let midi = note_to_midi(&note.step, note.octave);
                let freq = midi_to_freq(midi);

                play_note(freq);
            }
        }
    }
}