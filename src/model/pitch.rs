#[derive(Clone, Debug, PartialEq)]
pub struct Pitch {
    pub step: Step,
    pub octave: u8,
    pub alter: i8
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    C,
    D,
    E,
    F,
    G,
    A,
    B
}