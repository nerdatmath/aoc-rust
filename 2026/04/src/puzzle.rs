use std::str::FromStr;

pub use Color::Any;

#[derive(Debug)]
pub struct Puzzle(pub Box<[Barcode]>);

#[allow(unused)]
#[derive(Debug)]
pub enum ParseError {
    ParseColorError(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Any,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub fn from_char(ch: char) -> Result<Self, ParseError> {
        use Color::*;
        Ok(match ch {
            '?' => Any,
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => {
                return Err(ParseError::ParseColorError(ch));
            }
        })
    }
}

#[derive(Debug)]
pub struct Barcode(pub Box<[Color]>);

impl FromStr for Barcode {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.chars()
            .map(Color::from_char)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

#[test]
fn test_barcode() -> Result<(), ParseError> {
    use Color::*;
    assert_eq!(*Barcode::from_str("??b")?.0, [Any, Any, Blue]);
    Ok(())
}

impl FromStr for Puzzle {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines()
            .map(Barcode::from_str)
            .collect::<Result<_, _>>()
            .map(Puzzle)
    }
}

impl Color {
    pub fn is_any(&self) -> bool {
        self == &Any
    }

    pub fn unify(&mut self, other: &Self) -> bool {
        if other.is_any() {
            return true;
        }
        if self.is_any() {
            *self = *other;
            return true;
        }
        self == other
    }
}
