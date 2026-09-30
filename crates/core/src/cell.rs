#[derive(Copy, Clone, Debug, PartialEq)]
pub enum CellKind {
    Word,
    Filler,
}

#[derive(Debug, PartialEq)]
pub struct Cell {
    letter: char,
    kind: CellKind,
}

impl Cell {
    pub fn new(letter: char, kind: CellKind) -> Cell {
        Cell { letter, kind }
    }

    pub fn letter(&self) -> char {
        self.letter
    }

    pub fn kind(&self) -> CellKind {
        self.kind
    }
}
