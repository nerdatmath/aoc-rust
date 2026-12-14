use crate::puzzle::Puzzle;

pub fn run(input: &str) -> usize {
    use crate::puzzle::Waypoint::*;
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let mut dist = 0usize;
    let mut waypoint = Red;
    for w in [Red, Violet, Blue, Green, Yellow, Orange] {
        for &to in &puzzle.waypoints {
            if to == w {
                dist += waypoint.dist(&to);
                waypoint = to;
            }
        }
    }
    dist
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(run("rybryb"), 32);
        assert_eq!(run("vrvbvg"), 33);
        assert_eq!(run("groovyyoyo"), 55);
        assert_eq!(run("roygbvroygbvroygbv"), 103);
    }
}
