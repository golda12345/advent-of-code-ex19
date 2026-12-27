use std::{collections::HashMap, str::FromStr};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("parsed data is invalid")]
    InvalidData,
    #[error("cant read the file")]
    Io(#[from] std::io::Error),
    #[error("parse error")]
    ParseError(#[from] std::num::ParseIntError),
}

#[derive(Debug)]
pub enum Condition {
    Bigger,
    Smaller,
}

impl FromStr for Condition {
    type Err = DataError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "<" => Ok(Condition::Smaller),
            ">" => Ok(Condition::Bigger),
            _ => Err(DataError::InvalidData),
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RatingName {
    X,
    M,
    A,
    S,
}

impl FromStr for RatingName {
    type Err = DataError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "x" => Ok(RatingName::X),
            "m" => Ok(RatingName::M),
            "a" => Ok(RatingName::A),
            "s" => Ok(RatingName::S),
            _ => Err(DataError::InvalidData),
        }
    }
}

pub struct Rule {
    pub condition: Option<Condition>,
    pub rating_name: Option<RatingName>,
    pub value: Option<u32>,
    pub dest: String,
}

impl Rule {
    pub fn new(
        rating_name: Option<RatingName>,
        condition: Option<Condition>,
        value: Option<u32>,
        dest: String,
    ) -> Self {
        Self {
            rating_name,
            condition,
            value,
            dest,
        }
    }

    pub fn should_jump_to_dest(&self, ratings: &HashMap<RatingName, u32>) -> bool {
        match (&self.condition, &self.rating_name) {
            (None, _) => true,
            (_, None) => true,
            (Some(Condition::Bigger), Some(unwrapped_rating_name)) => {
                ratings[unwrapped_rating_name] > self.value.unwrap()
            }
            (Some(Condition::Smaller), Some(unwrapped_rating_name)) => {
                ratings[unwrapped_rating_name] < self.value.unwrap()
            }
        }
    }
}
