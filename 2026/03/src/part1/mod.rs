use crate::puzzle::Puzzle;

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let mut count = 0usize;
    for &(i, j) in puzzle.map.iter() {
        for size in 1..(puzzle.size.0 - i).min(puzzle.size.1 - j) {
            if puzzle.map.contains(&(i + size, j))
                && puzzle.map.contains(&(i, j + size))
                && puzzle.map.contains(&(i + size, j + size))
            {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::{EXAMPLE1, EXAMPLE2, EXAMPLE5, EXAMPLE30};

    #[test]
    fn test1() {
        for puzz in EXAMPLE1.split("\n\n") {
            assert_eq!(run(puzz), 1, "\n{puzz}\n");
        }
    }

    #[test]
    fn test2() {
        for puzz in EXAMPLE2.split("\n\n") {
            assert_eq!(run(puzz), 2, "\n{puzz}\n");
        }
    }

    #[test]
    fn test5() {
        for puzz in EXAMPLE5.split("\n\n") {
            assert_eq!(run(puzz), 5, "\n{puzz}\n");
        }
    }

    #[test]
    fn test30() {
        for puzz in EXAMPLE30.split("\n\n") {
            assert_eq!(run(puzz), 30, "\n{puzz}\n");
        }
    }
}
