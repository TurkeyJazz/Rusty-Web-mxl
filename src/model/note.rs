use crate::model::{
    Duration,
    Pitch
};

#[derive(Clone, Debug)]
pub struct Note {
    pub pitch: Pitch,
    pub duration: Duration,

    pub tie_start: bool,
    pub tie_stop: bool
}