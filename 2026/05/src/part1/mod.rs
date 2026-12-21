use std::collections::HashSet;

use crate::puzzle::Puzzle;

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let mut states: HashSet<usize> = HashSet::new();
    states.insert(0);
    for _ in 0..3 {
        for state in states.clone() {
            for &button in &puzzle.buttons {
                states.insert(button.apply(state));
            }
        }
    }
    states.into_iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(run("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }
}
