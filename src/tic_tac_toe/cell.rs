use core::fmt;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    X,
    O,
    Empty,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::X => write!(f, "X"),
            Cell::O => write!(f, "O"),
            Cell::Empty => write!(f, " "),
        }
    }
}
