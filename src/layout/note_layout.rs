#[derive(Clone, Debug, PartialEq)]
pub struct PositionedNote {
    pub note_index: usize,
    pub x: f32,
    pub y: f32,
    pub stem_up: bool
}