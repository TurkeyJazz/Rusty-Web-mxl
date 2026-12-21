use std::fmt;

#[derive(Debug)]
pub enum MusicXmlError {
    Xml(String),
    MissingElement(String),
    InvalidPitch
}

impl fmt::Display for MusicXmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Xml(msg) => {
                write!(f, "XML error: {}", msg)
            }

            Self::MissingElement(name) => {
                write!(f, "Missing element {}", name)
            }

            Self::InvalidPitch => {
                write!(f, "Invalid pitch")
            }
        }
    }
}