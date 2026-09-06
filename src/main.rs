use wordsearch::Wordsearch;

fn main() {
    println!("Welcome to wordsearch\n");

    let my_words = vec![
        "hello".to_string(),
        "thisislong".to_string(),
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
    use rand::seq::SliceRandom;
    use std::cmp::{Reverse, max};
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

            // sort words by length
            let mut words_by_length: Vec<&str> = words.iter().map(String::as_str).collect();
            words_by_length.sort_unstable_by_key(|w| Reverse(w.chars().count()));

            // todo - randomise start locations & directions for each word.
            // Create a vector of orderings, where each word hsa it's own
            // ordering. Each word's ordering contains all combinations of start
            // placement & direction, and these are separately randomised for
            // each word.
            //
            // In future, we want to try to favour placing words with higher
            // probability of crossing other words
            let directions = vec![Direction::Right, Direction::Down, Direction::RightDown];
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
