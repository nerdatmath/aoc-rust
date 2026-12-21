use crate::puzzle::{Barcode, Color, ParseError};

fn one_barcode_from_str(s: &str) -> Result<Barcode, ParseError> {
    s.chars()
        .filter(|ch| ch != &'\n')
        .map(Color::from_char)
        .collect::<Result<_, _>>()
        .map(Barcode)
}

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
    fewest_instructions(one_barcode_from_str(input).expect("parse failed"))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::EXAMPLE2;

    #[test]
    fn test1() {
        assert_eq!(run(EXAMPLE2), 16);
    }
}
