use crate::puzzle::Puzzle;
use bag::Bag;

pub fn run(input: &str) -> u64 {
    let puzzle: Puzzle = input.parse().expect("parse failed");
    let counts: Bag<u64> = puzzle.ids.into_iter().collect();
    let mut sorted_counts: Box<[(u64, usize)]> = counts.into_iter().collect();
    sorted_counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    sorted_counts[..3].into_iter().map(|(id, _)| id).product()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::EXAMPLE1;

    #[test]
    fn test1() {
        assert_eq!(run(EXAMPLE1), 186276);
    }
}
