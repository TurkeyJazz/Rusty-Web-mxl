pub mod model;
pub mod musicxml;
pub mod layout;
pub mod render;

use wasm_bindgen::prelude::*;
use model::Score;

#[wasm_bindgen]
pub struct RustyWebMxl {
    score: Score
}

#[wasm_bindgen]
impl RustyWebMxl {
    #[wasm_bindgen(constructor)]
    pub fn new(xml: &str) -> RustyWebMxl {
        console_error_panic_hook::set_once();

        RustyWebMxl {
            score: musicxml::parse(xml)
        }
    }

    pub fn render_svg(&self) -> String {
        let positioned = layout::layout_score(&self.score);
        
        render::render(&self.score, &positioned)
    }

    pub fn measure_count(&self) -> usize {
        self.score.measures.len()
    }

    pub fn note_count(&self) -> usize {
        self.score.measures.iter().map(|m| m.notes.len()).sum()
    }

    pub fn page_count(&self) -> usize {
        layout::layout_score(&self.score).pages.len()
    }
}