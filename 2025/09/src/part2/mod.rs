use crate::puzzle::{Position, Puzzle};

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    todo!()
}

#[test]
fn test1() {
    assert_eq!(run(crate::data::EXAMPLE1), 24);
}
