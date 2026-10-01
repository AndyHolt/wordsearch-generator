use crate::filler::random_letter;
use crate::placements::Placement;
use core::fmt;
use itertools::Itertools;
use log::debug;
use rand::Rng;
use std::fmt::Write;
use strum::EnumIter;

pub const MAX_GRID_DIMENSION: usize = 256;

#[derive(PartialEq, Eq, Debug)]
pub(crate) enum AddWordError {
    InvalidStartPosition,
    TooLong,
    Overflow,
    LetterCrash,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum SquareContent {
    Empty,
    Word(char),
    Filler(char),
}

impl fmt::Display for SquareContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_char(match self {
            Self::Empty => '.',
            Self::Word(ch) => *ch,
            Self::Filler(ch) => *ch,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, EnumIter, PartialOrd, Ord)]
pub enum Direction {
    Right,
    Down,
    Up,
    Left,
    RightDown,
    RightUp,
    LeftDown,
    LeftUp,
}

impl Direction {
    const fn delta(self) -> (i8, i8) {
        use Direction::*;
        match self {
            Right => (1, 0),
            Down => (0, 1),
            Up => (0, -1),
            Left => (-1, 0),
            RightDown => (1, 1),
            RightUp => (1, -1),
            LeftDown => (-1, 1),
            LeftUp => (-1, -1),
        }
    }

    const fn has_positive_component(self, axis: Direction) -> bool {
        let (ax, ay) = self.delta();
        let (bx, by) = axis.delta();
        ax * bx + ay * by > 0
    }
}

#[derive(Copy, Clone, Debug)]
pub(crate) struct Mark(usize);

#[derive(Debug, PartialEq)]
pub enum GridSizeError {
    ZeroDimension { width: usize, height: usize },
    DimensionTooLarge { width: usize, height: usize },
}

impl fmt::Display for GridSizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension { width, height } => write!(
                f,
                "Width and height must be positive. Got width: {width}; height: {height}."
            ),
            Self::DimensionTooLarge { width, height } => write!(
                f,
                "Width and height must be no more than {MAX_GRID_DIMENSION}, got width: {width}, height: {height}."
            ),
        }
    }
}

impl std::error::Error for GridSizeError {}

pub(crate) struct Grid {
    // todo - is pub the right approach for squares?
    pub squares: Vec<SquareContent>,
    width: usize,
    height: usize,
    trail: Vec<usize>,
}

impl Grid {
    pub(crate) fn new(width: usize, height: usize) -> Result<Self, GridSizeError> {
        if width == 0 || height == 0 {
            return Err(GridSizeError::ZeroDimension { width, height });
        }
        if width > MAX_GRID_DIMENSION || height > MAX_GRID_DIMENSION {
            return Err(GridSizeError::DimensionTooLarge { width, height });
        }

        Ok(Grid {
            squares: vec![SquareContent::Empty; width * height],
            width,
            height,
            trail: vec![],
        })
    }

    pub(crate) fn width(&self) -> usize {
        self.width
    }

    pub(crate) fn height(&self) -> usize {
        self.height
    }

    fn next_square(&self, start: usize, direction: Direction) -> Result<usize, AddWordError> {
        // validate start position
        if start >= self.squares.len() {
            return Err(AddWordError::InvalidStartPosition);
        }

        // If top row and moving up, error
        if start < self.width && direction.has_positive_component(Direction::Up) {
            return Err(AddWordError::Overflow);
        }
        // If last row and moving down, error
        if start >= (self.width * (self.height - 1))
            && direction.has_positive_component(Direction::Down)
        {
            return Err(AddWordError::Overflow);
        }
        // If first column and moving left, error
        if start.is_multiple_of(self.width) && direction.has_positive_component(Direction::Left) {
            return Err(AddWordError::Overflow);
        }
        // If last column and moving right, error
        if start % self.width == self.width - 1
            && direction.has_positive_component(Direction::Right)
        {
            return Err(AddWordError::Overflow);
        }

        let (dx, dy) = direction.delta();
        let offset = dy as isize * self.width as isize + dx as isize;
        let next_idx = start
            .checked_add_signed(offset)
            .ok_or(AddWordError::Overflow)?;
        Ok(next_idx)
    }

    pub(crate) fn get_mark(&self) -> Mark {
        Mark(self.trail.len())
    }

    pub(crate) fn unwind_trail(&mut self, mark: Mark) {
        while self.trail.len() > mark.0 {
            let square_idx = self.trail.pop().unwrap();
            self.squares[square_idx] = SquareContent::Empty;
        }
    }

    pub(crate) fn place_word(
        &mut self,
        word: &str,
        placement: Placement,
    ) -> Result<(), AddWordError> {
        debug!("attempting to place word {}", word);

        if word.chars().count() > self.width.max(self.height) {
            debug!("Word too long for grid");
            return Err(AddWordError::TooLong);
        }

        let mark = self.get_mark();
        let mut square_idx = placement.start();

        let mut word_iter = word.chars().peekable();
        while let Some(c) = word_iter.next() {
            debug!("Considering character {} in square {}", c, square_idx);
            if self.squares[square_idx] != SquareContent::Empty
                && self.squares[square_idx] != SquareContent::Word(c)
            {
                debug!("Hit non-empty, non-matching square");
                self.unwind_trail(mark);
                return Err(AddWordError::LetterCrash);
            }

            if self.squares[square_idx] != SquareContent::Word(c) {
                debug!("empty square: setting to char {}", c);
                self.trail.push(square_idx);
                self.squares[square_idx] = SquareContent::Word(c);
            }

            // if we've just placed the last character of the word, return
            // ok, otherwise check next square is reachable
            if word_iter.peek().is_none() {
                break;
            } else {
                let next_square_idx_result = self.next_square(square_idx, placement.direction());
                let Ok(next_square_idx) = next_square_idx_result else {
                    debug!("Next square is overflow");
                    self.unwind_trail(mark);
                    return Err(AddWordError::Overflow);
                };
                square_idx = next_square_idx
            }
        }

        debug!("Successfully placed word: {}", word);
        Ok(())
    }

    pub(crate) fn fill_empty(&mut self, rng: &mut impl Rng) {
        for s in self.squares.iter_mut() {
            if matches!(s, SquareContent::Empty) {
                *s = SquareContent::Filler(random_letter(rng));
            }
        }
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            self.squares
                .chunks(self.width)
                .format_with("\n", |chunk, g| g(&chunk.iter().format(" ")))
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator;

    #[test]
    fn direction_components_valid() {
        let cases = [
            // Non-exhaustive, but should be enough to catch major issues

            // Cardinal directions have positive components with self
            (Direction::Up, Direction::Up, true),
            (Direction::Down, Direction::Down, true),
            (Direction::Left, Direction::Left, true),
            (Direction::Right, Direction::Right, true),
            // Cardinal directions don't have *positive* component with opposite
            (Direction::Up, Direction::Down, false),
            (Direction::Down, Direction::Up, false),
            (Direction::Left, Direction::Right, false),
            (Direction::Right, Direction::Left, false),
            // Orthogonals are false
            (Direction::Up, Direction::Left, false),
            (Direction::Up, Direction::Right, false),
            (Direction::Down, Direction::Left, false),
            (Direction::Down, Direction::Right, false),
            (Direction::Left, Direction::Up, false),
            (Direction::Left, Direction::Down, false),
            (Direction::Right, Direction::Up, false),
            (Direction::Right, Direction::Down, false),
            // Each composite direction has expected cardinals
            (Direction::LeftUp, Direction::Up, true),
            (Direction::LeftUp, Direction::Down, false),
            (Direction::LeftUp, Direction::Left, true),
            (Direction::LeftUp, Direction::Right, false),
            (Direction::RightUp, Direction::Up, true),
            (Direction::RightUp, Direction::Down, false),
            (Direction::RightUp, Direction::Left, false),
            (Direction::RightUp, Direction::Right, true),
            (Direction::LeftDown, Direction::Up, false),
            (Direction::LeftDown, Direction::Down, true),
            (Direction::LeftDown, Direction::Left, true),
            (Direction::LeftDown, Direction::Right, false),
            (Direction::RightDown, Direction::Up, false),
            (Direction::RightDown, Direction::Down, true),
            (Direction::RightDown, Direction::Left, false),
            (Direction::RightDown, Direction::Right, true),
        ];

        for (dir1, dir2, expected) in cases {
            assert_eq!(
                dir1.has_positive_component(dir2),
                expected,
                "case: {dir1:?}, {dir2:?} expects {expected}"
            );
        }
    }

    #[test]
    fn creates_grid() {
        let grid = Grid::new(4, 5).unwrap();
        assert_eq!(grid.width, 4);
        assert_eq!(grid.height, 5);
        assert_eq!(grid.squares.len(), 20);
    }

    #[test]
    fn new_grid_errors_on_zero_width() {
        assert!(matches!(
            Grid::new(0, 5),
            Err(GridSizeError::ZeroDimension {
                width: 0,
                height: 5
            }),
        ));
    }

    #[test]
    fn new_grid_errors_on_zero_height() {
        assert!(matches!(
            Grid::new(4, 0),
            Err(GridSizeError::ZeroDimension {
                width: 4,
                height: 0
            }),
        ));
    }

    #[test]
    fn new_grid_errors_on_zero_width_and_height() {
        assert!(matches!(
            Grid::new(0, 0),
            Err(GridSizeError::ZeroDimension {
                width: 0,
                height: 0
            }),
        ));
    }

    const LARGE_DIMENSION: usize = MAX_GRID_DIMENSION + 1;

    #[test]
    fn new_grid_errors_on_large_width() {
        assert!(matches!(
            Grid::new(LARGE_DIMENSION, 5),
            Err(GridSizeError::DimensionTooLarge {
                width: LARGE_DIMENSION,
                height: 5
            }),
        ));
    }

    #[test]
    fn new_grid_errors_on_large_height() {
        assert!(matches!(
            Grid::new(4, LARGE_DIMENSION),
            Err(GridSizeError::DimensionTooLarge {
                width: 4,
                height: LARGE_DIMENSION,
            }),
        ));
    }

    #[test]
    fn new_grid_errors_on_large_width_and_height() {
        assert!(matches!(
            Grid::new(LARGE_DIMENSION, LARGE_DIMENSION),
            Err(GridSizeError::DimensionTooLarge {
                width: LARGE_DIMENSION,
                height: LARGE_DIMENSION,
            }),
        ));
    }

    #[test]
    fn gets_next_square() {
        let grid = Grid::new(3, 3).unwrap();

        for direction in Direction::iter() {
            let expected = match direction {
                Direction::LeftUp => 0,
                Direction::Up => 1,
                Direction::RightUp => 2,
                Direction::Left => 3,
                // N.B. 4 is starting square, no direction resolves to it
                Direction::Right => 5,
                Direction::LeftDown => 6,
                Direction::Down => 7,
                Direction::RightDown => 8,
            };
            assert_eq!(grid.next_square(4, direction), Ok(expected));
        }
    }

    #[test]
    fn next_square_errors_when_overflow() {
        let grid = Grid::new(3, 3).unwrap();

        // top row and moving up
        assert_eq!(
            grid.next_square(1, Direction::Up),
            Err(AddWordError::Overflow)
        );
        // last row and moving down
        assert_eq!(
            grid.next_square(7, Direction::Down),
            Err(AddWordError::Overflow)
        );
        // first column and moving left
        assert_eq!(
            grid.next_square(3, Direction::Left),
            Err(AddWordError::Overflow)
        );
        // last column and moving right
        assert_eq!(
            grid.next_square(5, Direction::Right),
            Err(AddWordError::Overflow)
        );
    }

    #[test]
    fn next_square_invalid_start_square() {
        let grid = Grid::new(3, 3).unwrap();
        assert_eq!(
            grid.next_square(9, Direction::Right),
            Err(AddWordError::InvalidStartPosition)
        );
    }

    #[test]
    fn place_word_errors_for_too_long_word() {
        let mut grid = Grid::new(3, 3).unwrap();

        assert_eq!(
            grid.place_word("long", Placement::new(0, Direction::Right),),
            Err(AddWordError::TooLong),
        );
    }

    #[test]
    fn place_word_no_error_for_unicode_chars_which_fit() {
        let mut grid = Grid::new(3, 3).unwrap();

        assert!(
            grid.place_word("déf", Placement::new(0, Direction::Right))
                .is_ok()
        );
    }

    #[test]
    fn simple_word_placement() {
        let mut grid = Grid::new(4, 2).unwrap();
        assert_eq!(
            grid.place_word("word", Placement::new(0, Direction::Right),),
            Ok(()),
        )
    }

    #[test]
    fn word_placement_overflow() {
        let mut grid = Grid::new(4, 2).unwrap();
        let prev = grid.squares.clone();
        assert_eq!(
            grid.place_word("word", Placement::new(2, Direction::Right),),
            Err(AddWordError::Overflow),
        );
        assert_eq!(grid.squares, prev);
    }

    #[test]
    fn word_placement_with_crossing() {
        let mut grid = Grid::new(4, 4).unwrap();
        let _ = grid.place_word("word", Placement::new(4, Direction::Right));
        assert_eq!(
            grid.place_word("grid", Placement::new(2, Direction::Down),),
            Ok(()),
        );
    }

    #[test]
    fn word_placement_with_crash() {
        let mut grid = Grid::new(4, 4).unwrap();
        let _ = grid.place_word("word", Placement::new(4, Direction::Right));
        let prev = grid.squares.clone();
        assert_eq!(
            grid.place_word("grid", Placement::new(1, Direction::Down),),
            Err(AddWordError::LetterCrash),
        );
        assert_eq!(grid.squares, prev);
    }
}
