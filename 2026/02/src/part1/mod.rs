use crate::puzzle::{Puzzle, Waypoint};

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let (_, dist) = puzzle
        .waypoints
        .into_iter()
        .fold((Waypoint::Red, 0), |(from, dist), to| {
            (to, dist + from.dist(&to))
        });
    dist
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::{EXAMPLE1, EXAMPLE2, EXAMPLE3, EXAMPLE4};

    #[test]
    fn test1() {
        assert_eq!(run(EXAMPLE1), 16);
        assert_eq!(run(EXAMPLE2), 11);
        assert_eq!(run(EXAMPLE3), 30);
        assert_eq!(run(EXAMPLE4), 35);
    }
}
