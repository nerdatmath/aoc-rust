use std::{num::ParseIntError, str::FromStr};
use thiserror::Error;

#[derive(Debug)]
pub struct Puzzle {
    pub ids: Box<[u64]>,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("{0}")]
    ParseIntError(#[from] ParseIntError),
}

impl FromStr for Puzzle {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            ids: s
                .split('\n')
                .map(FromStr::from_str)
                .collect::<Result<_, _>>()?,
        })
    }
}
