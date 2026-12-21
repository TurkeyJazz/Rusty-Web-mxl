use crate::model::{
    Clef,
    KeySignature,
    Measure,
    TimeSignature
};

#[derive(Clone, Debug)]
pub struct Score {
    pub title: Option<String>,
    pub clef: Clef,
    pub key_signature: KeySignature,
    pub time_signature: TimeSignature,
    pub measures: Vec<Measure>
}