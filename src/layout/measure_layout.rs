use super::note_layout::PositionedNote;

#[derive(Clone, Debug)]
pub struct PositionedMeasure {
    pub measure_index: usize,
    pub x: f32,
    pub staff_y: f32,
    pub width: f32,
    pub page_index: usize,
    pub system_index: usize,
    pub notes: Vec<PositionedNote>,
}

impl PositionedMeasure {
    pub fn barline_x(&self) -> f32 { self.x + self.width }
}
