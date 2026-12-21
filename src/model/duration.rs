#[derive(Clone, Debug)]
pub enum NoteValue {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    ThirtySecond
}

#[derive(Clone, Debug)]
pub struct Duration {
    pub value: NoteValue,
    pub dots: u8
}