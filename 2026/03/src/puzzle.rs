use std::{collections::HashSet, str::FromStr};

#[derive(Debug)]
pub struct Puzzle {
    pub map: HashSet<(usize, usize)>,
    pub size: (usize, usize),
}

#[derive(Debug)]
pub struct ParseError;

impl FromStr for Puzzle {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = HashSet::<(usize, usize)>::new();
        let mut size = (0usize, 0usize);
        for (i, line) in s.lines().enumerate() {
            size.0 += 1;
            for (j, ch) in line.char_indices() {
                if j >= size.1 {
                    size.1 = j + 1;
                }
                match ch {
                    '#' => {
                        map.insert((i, j));
                    }
                    '.' => {}
                    _ => return Err(ParseError),
                };
            }
        }
        Ok(Self { map, size })
    }
}
