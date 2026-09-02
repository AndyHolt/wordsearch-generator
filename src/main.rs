use wordsearch::Wordsearch;

fn main() {
    println!("Welcome to wordsearch\n");

    let my_words = vec![
        "hello".to_string(),
        // "world".to_string()
    ];

    let my_wordsearch = Wordsearch::new(my_words, 10, 10);
    print!("{}", my_wordsearch);
}

pub mod wordsearch {
    use core::fmt;
    use itertools::Itertools;
    use std::cmp::max;
    use std::fmt::Write;

    #[derive(Clone, PartialEq, Eq, Debug)]
    enum SquareContent {
        Empty,
        Word(char),
        // Filler(char),
    }

    impl fmt::Display for SquareContent {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_char(match self {
                SquareContent::Empty => '.',
                SquareContent::Word(ch) => *ch,
                // SquareContent::Filler(ch) => *ch,
            })
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub enum AddWordError {
        TooLong,
        Overflow,
        LetterCrash,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
                Down => (0, -1),
                Up => (0, 1),
                Left => (-1, 0),
                RightDown => (1, -1),
                RightUp => (1, 1),
                LeftDown => (-1, -1),
                LeftUp => (-1, 1),
            }
        }

        const fn has_positive_component(self, axis: Direction) -> bool {
            let (ax, ay) = self.delta();
            let (bx, by) = axis.delta();
            ax * bx + ay * by > 0
        }
    }

    pub struct Grid {
        squares: Vec<SquareContent>,
        width: usize,
        height: usize,
    }

    impl Grid {
        pub fn new(width: usize, height: usize) -> Self {
            Grid {
                squares: vec![SquareContent::Empty; width * height],
                width,
                height,
            }
        }

        fn next_square(&self, start: usize, direction: Direction) -> Result<usize, AddWordError> {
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
            if start.is_multiple_of(self.width) && direction.has_positive_component(Direction::Left)
            {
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

        fn unwind_trail(&mut self, trail: Vec<usize>) {
            for idx in trail.iter().rev() {
                self.squares[*idx] = SquareContent::Empty;
            }
        }

        pub fn place_word(
            &mut self,
            word: &str,
            start: usize,
            direction: Direction,
        ) -> Result<(), AddWordError> {
            if word.len() > max(self.width, self.height) {
                return Err(AddWordError::TooLong);
            }

            let mut trail: Vec<usize> = vec![];
            let mut square_idx = start;

            for c in word.chars() {
                if self.squares[square_idx] != SquareContent::Empty
                    && self.squares[square_idx] != SquareContent::Word(c)
                {
                    self.unwind_trail(trail);
                    return Err(AddWordError::LetterCrash);
                }

                if self.squares[square_idx] != SquareContent::Word(c) {
                    trail.push(square_idx);
                    self.squares[square_idx] = SquareContent::Word(c);
                }

                let next_square_idx_result = self.next_square(square_idx, direction);
                let Ok(next_square_idx) = next_square_idx_result else {
                    self.unwind_trail(trail);
                    return Err(AddWordError::Overflow);
                };
                square_idx = next_square_idx
            }

            Ok(())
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

    pub struct Wordsearch {
        grid: Grid,
        words: Vec<String>,
    }

    impl Wordsearch {
        pub fn new(words: Vec<String>, width: usize, height: usize) -> Self {
            let mut grid = Grid::new(width, height);
            for word in words.iter() {
                let Ok(_) = grid.place_word(word, 0, Direction::Right) else {
                    panic!("Couldn't place word");
                };
            }

            Self { grid, words }
        }
    }

    impl fmt::Display for Wordsearch {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.grid)?;
            write!(f, "\n\n{}", self.words.iter().format("\n"))?;
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn creates_grid() {
            let grid = Grid::new(4, 5);
            assert_eq!(grid.width, 4);
            assert_eq!(grid.height, 5);
            assert_eq!(grid.squares.len(), 20);
        }
    }
}
