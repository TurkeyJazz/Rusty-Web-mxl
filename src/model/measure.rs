use crate::model::Note;

#[derive(Clone, Debug)]
pub struct Measure {
    pub number: usize,
    pub notes: Vec<Note>,

    pub repeat_start: bool,
    pub repeat_end: bool
}