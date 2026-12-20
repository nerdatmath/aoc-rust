use crate::puzzle::{Barcode, Color, Puzzle};

fn fewest_instructions(b: Barcode) -> usize {
    for c in 1usize.. {
        let mut instructions = vec![Color::Any; c];
        if b.0
            .iter()
            .enumerate()
            .all(|(i, color)| instructions[i % c].unify(color))
        {
            return c;
        }
    }
    unreachable!()
}

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    puzzle.0.into_iter().map(fewest_instructions).sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::EXAMPLE1;

    #[test]
    fn test1() {
        assert_eq!(run(EXAMPLE1), 16);
    }
}
