use crate::model::*;

pub fn validate_score(score: &Score) -> bool {
    !score.measures.is_empty()
}