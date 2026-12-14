use std::str::FromStr;

#[derive(Debug)]
pub struct Puzzle {
    pub waypoints: Box<[Waypoint]>,
}

#[derive(Debug)]
pub enum ParseError {
    ParseWaypointError(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<u8> for Waypoint {
    type Error = ParseError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use Waypoint::*;
        Ok(match value {
            b'r' => Red,
            b'o' => Orange,
            b'y' => Yellow,
            b'g' => Green,
            b'b' => Blue,
            b'v' => Violet,
            _ => {
                return Err(ParseError::ParseWaypointError(value));
            }
        })
    }
}

impl From<Waypoint> for usize {
    fn from(value: Waypoint) -> Self {
        use Waypoint::*;
        match value {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        }
    }
}

impl Waypoint {
    pub fn dist(&self, other: &Self) -> usize {
        (((usize::from(*other) + 5 - usize::from(*self)) % 6) + 1).into()
    }
}

#[test]
fn test_dist() {
    use Waypoint::*;
    for x in [Red, Orange, Yellow, Green, Blue, Violet] {
        assert_eq!(x.dist(&x), 6);
    }
    assert_eq!(Red.dist(&Orange), 1);
    assert_eq!(Violet.dist(&Red), 1);
    assert_eq!(Violet.dist(&Green), 4);
}

impl FromStr for Puzzle {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let waypoints = s
            .as_bytes()
            .into_iter()
            .copied()
            .map(Waypoint::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Self { waypoints })
    }
}
