use crate::puzzle::Puzzle;

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    puzzle.rects_iter().map(|r| r.size()).max().unwrap()
}

#[test]
fn test1() {
    assert_eq!(run(crate::data::EXAMPLE1), 50);
}
