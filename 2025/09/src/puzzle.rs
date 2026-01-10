use parse_display::{Display, FromStr};
use parse_display_with::formats::delimiter;

#[derive(Debug, Display, FromStr)]
#[display("{positions}")]
pub struct Puzzle {
    #[display(with=delimiter("\n"))]
    pub positions: Box<[Position]>,
}

#[derive(Clone, Copy, Debug, Display, FromStr, Eq, Hash, PartialEq, PartialOrd, Ord)]
#[display("{0},{1}")]
pub struct Position(pub usize, pub usize);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct Rectangle(pub Position, pub Position);

impl Rectangle {
    pub fn size(&self) -> usize {
        (self.1.0 - self.0.0 + 1) * (self.1.1 - (self.0.1) + 1)
    }
}

impl Puzzle {
    pub fn rects_iter(&self) -> impl Iterator<Item = Rectangle> {
        (0..self.positions.len()).flat_map(move |i| {
            (i + 1..self.positions.len()).map(move |j| {
                let (a, b) = (self.positions[i], self.positions[j]);
                Rectangle(
                    Position(a.0.min(b.0), a.1.min(b.1)),
                    Position(a.0.max(b.0), a.1.max(b.1)),
                )
            })
        })
    }
}
