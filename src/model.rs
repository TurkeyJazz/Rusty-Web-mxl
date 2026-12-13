#[derive(Clone, Debug)]
pub struct Score {
    pub measures: Vec<Measure>,
}

#[derive(Clone, Debug)]
pub struct Measure {
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub step: String,
    pub octave: u8,
    pub duration: u32,
}