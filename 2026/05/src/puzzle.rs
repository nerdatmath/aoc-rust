use parse_display::FromStr;
use parse_display_with::formats::delimiter;

#[derive(Debug, FromStr, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    #[from_str(regex = r"\[(?<0>\d+)\]")]
    Number(u8),
    #[from_str(regex = r"\[\*(?<0>\d+)\]")]
    Multiply(u8),
    #[from_str(regex = r"\[/(?<0>\d+)\]")]
    Divide(u8),
    #[from_str(regex = r"\[(?<0>\d+)->(?<1>\d+)\]")]
    Replace(u8, u8),
    #[display("[oct]")]
    ToOctal,
    #[display("[bksp]")]
    Backspace,
}

#[derive(Debug, FromStr)]
#[display("{buttons}")]
pub struct Puzzle {
    #[from_str(with=delimiter(" "))]
    pub buttons: Box<[Button]>,
}

#[test]
fn test_button_from_str() {
    assert_eq!("[0]".parse::<Button>().unwrap(), Button::Number(0));
}

impl Button {
    pub fn apply(&self, state: usize) -> usize {
        match *self {
            Button::Number(n) => {
                let digits = n.ilog10() + 1;
                state * 10usize.pow(digits) + (n as usize)
            }
            Button::Multiply(n) => state * (n as usize),
            Button::Divide(n) => state / (n as usize),
            Button::Replace(a, b) => state
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::ToOctal => format!("{state:o}").parse().unwrap(),
            Button::Backspace => state / 10,
        }
    }
}
