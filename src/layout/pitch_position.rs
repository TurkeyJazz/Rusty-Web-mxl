use crate::model::{Pitch, Step};

pub fn pitch_to_y(pitch: &Pitch, staff_y: f32, line_spacing: f32) -> f32 {
    let degree = match pitch.step {
        Step::C => 0,
        Step::D => 1,
        Step::E => 2,
        Step::F => 3,
        Step::G => 4,
        Step::A => 5,
        Step::B => 6
    };
    let distance = (i32::from(pitch.octave) - 4) * 7 + degree - 2;
    staff_y + 4.0 * line_spacing - distance as f32 * (line_spacing / 2.0)
}