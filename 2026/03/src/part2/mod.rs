use crate::puzzle::Puzzle;

pub fn run(input: &str) -> usize {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let mut count = 0usize;
    for &(i, j) in puzzle.map.iter() {
        for size in 1..(puzzle.size.0 - i).max(puzzle.size.1 - j) {
            for offs in 0..size.min(i + 1) {
                if puzzle.map.contains(&(i + size - offs, j + offs))
                    && puzzle.map.contains(&(i - offs, j + size - offs))
                    && puzzle.map.contains(&(i + size - offs - offs, j + size))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        const EXAMPLES: &'static str = "\
#...#
.....
.....
.....
#...#

.#...
....#
.....
#....
...#.

..#..
.....
#...#
.....
..#..

....#..
.......
#......
.......
......#
.......
..#....";
        for puzz in EXAMPLES.split("\n\n") {
            assert_eq!(run(puzz), 1, "\n{puzz}\n");
        }
    }
}
