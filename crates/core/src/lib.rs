use wordsearch::Wordsearch;

pub fn run() {
    println!("Welcome to wordsearch\n");

    let my_words = vec![
        "Hello".to_string(),
        "ThisislOng".to_string(),
        "world".to_string(),
        "foo".to_string(),
        "bar".to_string(),
        "baz".to_string(),
        "bim".to_string(),
        "x".to_string(),
    ];

    let my_wordsearch = Wordsearch::new(my_words, 10, 10);
    print!("{}", my_wordsearch);
}

pub mod wordsearch {
    use core::fmt;
    use itertools::Itertools;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand::seq::{IndexedRandom, SliceRandom};
    use std::cmp::{Reverse, max};
    use std::fmt::Write;
    use strum::EnumIter;

    #[derive(Clone, PartialEq, Eq, Debug)]
    enum SquareContent {
        Empty,
        Word(char),
        Filler(char),
    }

    impl fmt::Display for SquareContent {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_char(match self {
                SquareContent::Empty => '.',
                SquareContent::Word(ch) => *ch,
                SquareContent::Filler(ch) => *ch,
            })
        }
    }

    #[derive(PartialEq, Eq, Debug)]
    pub enum AddWordError {
        InvalidStartPosition,
        TooLong,
        Overflow,
        LetterCrash,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug, EnumIter)]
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
    struct Mark(usize);

    pub struct Grid {
        squares: Vec<SquareContent>,
        width: usize,
        height: usize,
        trail: Vec<usize>,
    }

    impl Grid {
        pub fn new(width: usize, height: usize) -> Self {
            Grid {
                squares: vec![SquareContent::Empty; width * height],
                width,
                height,
                trail: vec![],
            }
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

        fn get_mark(&self) -> Mark {
            Mark(self.trail.len())
        }

        fn unwind_trail(&mut self, mark: Mark) {
            while self.trail.len() > mark.0 {
                let square_idx = self.trail.pop().unwrap();
                self.squares[square_idx] = SquareContent::Empty;
            }
        }

        pub fn place_word(&mut self, word: &str, placement: Placement) -> Result<(), AddWordError> {
            println!("attempting to place word {}", word);

            if word.len() > max(self.width, self.height) {
                println!("Word too long for grid");
                return Err(AddWordError::TooLong);
            }

            let mark = self.get_mark();
            let mut square_idx = placement.start;

            let mut word_iter = word.chars().peekable();
            while let Some(c) = word_iter.next() {
                println!("Considering character {} in square {}", c, square_idx);
                if self.squares[square_idx] != SquareContent::Empty
                    && self.squares[square_idx] != SquareContent::Word(c)
                {
                    println!("Hit non-empty, non-matching square");
                    self.unwind_trail(mark);
                    return Err(AddWordError::LetterCrash);
                }

                if self.squares[square_idx] != SquareContent::Word(c) {
                    println!("empty square: setting to char {}", c);
                    self.trail.push(square_idx);
                    self.squares[square_idx] = SquareContent::Word(c);
                }

                // if we've just placed the last character of the word, return
                // ok, otherwise check next square is reachable
                if word_iter.peek().is_none() {
                    break;
                } else {
                    let next_square_idx_result = self.next_square(square_idx, placement.direction);
                    let Ok(next_square_idx) = next_square_idx_result else {
                        println!("Next square is overflow");
                        self.unwind_trail(mark);
                        return Err(AddWordError::Overflow);
                    };
                    square_idx = next_square_idx
                }
            }

            println!("Successfully placed word");
            Ok(())
        }

        pub fn fill_empty(&mut self) {
            for s in self.squares.iter_mut() {
                if matches!(s, SquareContent::Empty) {
                    *s = SquareContent::Filler(random_letter());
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

    pub struct Wordsearch {
        grid: Grid,
        words: Vec<String>,
    }

    impl Wordsearch {
        pub fn new(words: Vec<String>, width: usize, height: usize) -> Self {
            let mut grid = Grid::new(width, height);

            // Normalise words for use in grid. But keep exact input for word list
            let normalised_words: Vec<String> = words.iter().map(|w| normalise_word(w)).collect();

            // sort words by length
            let mut words_by_length: Vec<&str> =
                normalised_words.iter().map(String::as_str).collect();
            words_by_length.sort_unstable_by_key(|w| Reverse(w.chars().count()));

            // todo - make directions a config parameter (function argument here)
            let directions = vec![Direction::Right, Direction::Down, Direction::RightDown];
            // todo - favour placing words crossing other words
            let word_placements =
                shuffled_word_placements(words.len(), grid.squares.len(), directions);

            let mut word_idx = 0;
            let mut grid_start_idx = 0;
            let mut mark_stack: Vec<Mark> = vec![];
            let mut word_placement_stack: Vec<usize> = vec![];

            // while word_idx < words.len() {
            println!("starting words loop");
            'words: loop {
                println!("Start of words loop.");
                println!("word index: {}", word_idx);
                println!("grid start index: {}", grid_start_idx);
                println!("mark stack: {:?}", mark_stack);
                println!("word placement stack: {:?}", word_placement_stack);

                mark_stack.push(grid.get_mark());

                // while grid_start_idx < grid.squares.len() {
                'placement: loop {
                    let Ok(_) = grid.place_word(
                        words_by_length[word_idx],
                        word_placements[word_idx][grid_start_idx],
                    ) else {
                        println!("Word placement failed");

                        // Word placement failed
                        // If more placements to try, try next one
                        if grid_start_idx < grid.squares.len() - 1 {
                            grid_start_idx += 1;
                            continue 'placement;
                        }
                        // Otherwise, we've reached a dead end.
                        // unwind last successfully placed word
                        grid.unwind_trail(mark_stack.pop().unwrap());
                        // go back to previous word. If there's no previous word, panic
                        if word_idx == 0 {
                            panic!("Unable to place all words");
                        }
                        word_idx -= 1;
                        // resume placement of previous word from next placement possibility
                        grid_start_idx = word_placement_stack.pop().unwrap();
                        break 'placement;
                    };
                    // Word successfully placed, move onto next word
                    // capture current word's placement, so we can resume from next place if backtracking required
                    println!("Successfully placed word");
                    word_placement_stack.push(grid_start_idx);
                    word_idx += 1;
                    grid_start_idx = 0;
                    break 'placement;
                }
                println!(
                    "Reached end of words loop, with word_idx: {}, words.len: {}",
                    word_idx,
                    words.len()
                );
                if word_idx == words.len() {
                    break 'words;
                }
            }

            // todo - fill empty grid squares with letters
            // level 1: plain random sampling of letters
            // level 2: sample based on english letter frequencies
            // level 3: sample based on word list frequencies, and english letter frequencies
            // level 4: place bigrams, not just single letters
            // (maybe allow custom behaviour for different difficulty levels?)
            grid.fill_empty();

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

    fn normalise_word(word: &str) -> String {
        word.chars()
            .filter(|c| c.is_alphabetic())
            .flat_map(|c| c.to_lowercase())
            .collect()
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Placement {
        start: usize,
        direction: Direction,
    }

    fn shuffled_word_placements(
        n_words: usize,
        n_squares: usize,
        directions: Vec<Direction>,
    ) -> Vec<Vec<Placement>> {
        let all_placements: Vec<Placement> = (0..n_squares)
            .cartesian_product(directions.iter().copied())
            .map(|(start, direction)| Placement { start, direction })
            .collect();

        let mut rng = StdRng::seed_from_u64(42);
        // Create n_words independently shuffled placements
        (0..n_words)
            .map(|_| {
                let mut p = all_placements.clone();
                p.shuffle(&mut rng);
                p
            })
            .collect()
    }

    const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

    fn random_letter() -> char {
        *LETTERS.choose(&mut rand::rng()).unwrap() as char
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
            let grid = Grid::new(4, 5);
            assert_eq!(grid.width, 4);
            assert_eq!(grid.height, 5);
            assert_eq!(grid.squares.len(), 20);
        }

        #[test]
        fn gets_next_square() {
            let grid = Grid::new(3, 3);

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
            let grid = Grid::new(3, 3);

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
            let grid = Grid::new(3, 3);
            assert_eq!(
                grid.next_square(9, Direction::Right),
                Err(AddWordError::InvalidStartPosition)
            );
        }

        #[test]
        fn place_word_errors_for_too_long_word() {
            let mut grid = Grid::new(3, 3);

            assert_eq!(
                grid.place_word(
                    "long",
                    Placement {
                        start: 0,
                        direction: Direction::Right
                    }
                ),
                Err(AddWordError::TooLong),
            );
        }

        #[test]
        fn simple_word_placement() {
            let mut grid = Grid::new(4, 2);
            assert_eq!(
                grid.place_word(
                    "word",
                    Placement {
                        start: 0,
                        direction: Direction::Right
                    }
                ),
                Ok(()),
            )
        }

        #[test]
        fn word_placement_overflow() {
            let mut grid = Grid::new(4, 2);
            let prev = grid.squares.clone();
            assert_eq!(
                grid.place_word(
                    "word",
                    Placement {
                        start: 2,
                        direction: Direction::Right
                    }
                ),
                Err(AddWordError::Overflow),
            );
            assert_eq!(grid.squares, prev);
        }

        #[test]
        fn word_placement_with_crossing() {
            let mut grid = Grid::new(4, 4);
            let _ = grid.place_word(
                "word",
                Placement {
                    start: 4,
                    direction: Direction::Right,
                },
            );
            assert_eq!(
                grid.place_word(
                    "grid",
                    Placement {
                        start: 2,
                        direction: Direction::Down
                    }
                ),
                Ok(()),
            );
        }

        #[test]
        fn word_placement_with_crash() {
            let mut grid = Grid::new(4, 4);
            let _ = grid.place_word(
                "word",
                Placement {
                    start: 4,
                    direction: Direction::Right,
                },
            );
            let prev = grid.squares.clone();
            assert_eq!(
                grid.place_word(
                    "grid",
                    Placement {
                        start: 1,
                        direction: Direction::Down
                    }
                ),
                Err(AddWordError::LetterCrash),
            );
            assert_eq!(grid.squares, prev);
        }

        #[test]
        fn words_normalise() {
            assert_eq!(normalise_word("word"), "word");
            assert_eq!(normalise_word("Word"), "word");
            assert_eq!(normalise_word("WORD"), "word");

            assert_eq!(normalise_word("word1"), "word");
            assert_eq!(normalise_word(" word "), "word");
            assert_eq!(normalise_word("wo rd"), "word");
            assert_eq!(normalise_word("w'o-r*d"), "word");
        }
    }
}
