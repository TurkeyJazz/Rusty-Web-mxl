use crate::model::Measure;

pub fn measure_min_width(measure: &Measure, minimum: f32, per_note: f32) -> f32 {
    minimum.max(28.0 + (measure.notes.len() as f32) * per_note)
}