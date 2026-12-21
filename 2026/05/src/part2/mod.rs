use std::collections::HashSet;

use crate::puzzle::Puzzle;

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let mut states: HashSet<usize> = HashSet::new();
    states.insert(0);
    loop {
        let oldstates = states.clone();
        for &state in &oldstates {
            for &button in &puzzle.buttons {
                let newstate = button.apply(state);
                if newstate < 10_000 {
                    states.insert(button.apply(state));
                }
            }
        }
        if states == oldstates {
            break;
        }
    }
    states.into_iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(run("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
