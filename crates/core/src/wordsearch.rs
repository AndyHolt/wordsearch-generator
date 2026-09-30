use core::fmt;
use itertools::Itertools;
use rand::SeedableRng;
use rand::rngs::ChaCha8Rng;
use std::cmp::Reverse;
use std::collections::HashSet;

use crate::Cell;
use crate::cell::CellKind;
use crate::grid::{Direction, Grid, GridSizeError, Mark, SquareContent};
use crate::placements::{Placement, shuffled_word_placements};
use crate::words::normalise_word;

#[derive(Debug, PartialEq)]
pub enum GenerateError {
    InvalidGridSize(GridSizeError),
    CouldNotFitWords(FitWordsError),
    NoWords,
    NoDirections,
    WordTooLong { word: String },
    WordContainsNoUsableCharacters { word: String },
    DuplicateWord { word: String },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGridSize(err) => write!(f, "could not create grid: {err}"),
            Self::CouldNotFitWords(err) => write!(f, "could not fix words in grid: {err}"),
            Self::NoWords => write!(f, "no words provided"),
            Self::NoDirections => write!(f, "no directions provided"),
            Self::WordTooLong { word } => {
                write!(f, "normalised word too long to fit in grid: {word}")
            }
            Self::WordContainsNoUsableCharacters { word } => {
                write!(f, "word \"{word}\" contains no usable characters")
            }
            Self::DuplicateWord { word } => {
                write!(f, "word \"{word}\" is duplicate (in normalised form)")
            }
        }
    }
}

impl std::error::Error for GenerateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidGridSize(err) => Some(err),
            Self::CouldNotFitWords(err) => Some(err),
            Self::NoWords => None,
            Self::NoDirections => None,
            Self::WordTooLong { .. } => None,
            Self::WordContainsNoUsableCharacters { .. } => None,
            Self::DuplicateWord { .. } => None,
        }
    }
}

pub struct Wordsearch {
    grid: Grid,
    words: Vec<String>,
}

impl Wordsearch {
    pub fn new(
        words: Vec<String>,
        mut directions: Vec<Direction>,
        width: usize,
        height: usize,
        seed: u64,
    ) -> Result<Self, GenerateError> {
        let mut grid = Grid::new(width, height).map_err(GenerateError::InvalidGridSize)?;

        if words.is_empty() {
            return Err(GenerateError::NoWords);
        }

        if directions.is_empty() {
            return Err(GenerateError::NoDirections);
        }
        // Dedup direction. First sort, as dedup() only works with adjacent elements
        directions.sort_unstable();
        directions.dedup();

        // Normalise words for use in grid. But keep exact input for word list
        let normalised_words: Vec<String> = words.iter().map(|w| normalise_word(w)).collect();

        let mut seen = HashSet::new();
        for (original, normalised) in words.iter().zip(&normalised_words) {
            if normalised.chars().count() == 0 {
                return Err(GenerateError::WordContainsNoUsableCharacters {
                    word: original.clone(),
                });
            }
            if !seen.insert(normalised.as_str()) {
                return Err(GenerateError::DuplicateWord {
                    word: original.clone(),
                });
            }
        }

        // sort words by length
        let mut words_by_length: Vec<&str> = normalised_words.iter().map(String::as_str).collect();
        words_by_length.sort_unstable_by_key(|w| Reverse(w.chars().count()));

        if words_by_length[0].chars().count() > width.max(height) {
            return Err(GenerateError::WordTooLong {
                word: words_by_length[0].to_string(),
            });
        }

        // todo - favour placing words crossing other words
        let mut placement_rng = generation_rng(seed, 0);
        let word_placements = shuffled_word_placements(
            words.len(),
            grid.squares.len(),
            directions,
            &mut placement_rng,
        );

        fit_words(&mut grid, &words_by_length, &word_placements)
            .map_err(GenerateError::CouldNotFitWords)?;

        // todo - fill empty grid squares with letters
        // level 1: plain random sampling of letters
        // level 2: sample based on english letter frequencies
        // level 3: sample based on word list frequencies, and english letter frequencies
        // level 4: place bigrams, not just single letters
        // (maybe allow custom behaviour for different difficulty levels?)
        let mut filler_rng = generation_rng(seed, 1);
        grid.fill_empty(&mut filler_rng);

        Ok(Self { grid, words })
    }
}

// Read-only, public interface for a generated wordsearch
impl Wordsearch {
    pub fn width(&self) -> usize {
        self.grid.width()
    }

    pub fn height(&self) -> usize {
        self.grid.height()
    }

    pub fn words(&self) -> &[String] {
        &self.words
    }

    // One cell per square, in grid.squares order
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.grid.squares.iter().map(|square| match square {
            SquareContent::Word(letter) => Cell::new(*letter, CellKind::Word),
            SquareContent::Filler(letter) => Cell::new(*letter, CellKind::Filler),
            SquareContent::Empty => unreachable!("generated wordsearch has no empty cells"),
        })
    }
}

// Domain-separate the streams so changing the placement draw count does not
// also change filler for an otherwise identical layout.
fn generation_rng(seed: u64, domain: u8) -> ChaCha8Rng {
    let mut bytes = [0; 32];
    bytes[..8].copy_from_slice(&seed.to_le_bytes());
    bytes[8] = domain;
    ChaCha8Rng::from_seed(bytes)
}

impl fmt::Display for Wordsearch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.grid)?;
        write!(f, "\n\n{}", self.words.iter().format("\n"))?;
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub struct FitWordsError;

impl fmt::Display for FitWordsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not fit words")
    }
}

impl std::error::Error for FitWordsError {}

fn fit_words(
    grid: &mut Grid,
    words: &[&str],
    placements: &[Vec<Placement>],
) -> Result<(), FitWordsError> {
    let mut word_idx = 0;
    let mut word_placement_idx = vec![0; words.len()];
    let mut mark_stack: Vec<Mark> = vec![];

    while word_idx < words.len() {
        // Handle backtracking if word_idx and word_placement_idx state require
        if word_placement_idx[word_idx] >= placements[word_idx].len() {
            if word_idx == 0 {
                return Err(FitWordsError);
            }

            // Reset current word so next time this word starts from first placement
            word_placement_idx[word_idx] = 0;

            // Remove previously placed word
            grid.unwind_trail(
                mark_stack
                    .pop()
                    .expect("every successfully placed word has a mark"),
            );

            // go back to last word, starting at it's next placement
            // if it has no next placement, that will be caught at start of next loop iteration
            word_idx -= 1;
            word_placement_idx[word_idx] += 1;
            continue;
        }

        // Capture mark before placing word to allow unwind if necessary
        let mark = grid.get_mark();

        if grid
            .place_word(
                words[word_idx],
                placements[word_idx][word_placement_idx[word_idx]],
            )
            .is_ok()
        {
            mark_stack.push(mark);
            word_idx += 1;
        } else {
            word_placement_idx[word_idx] += 1;
        }
    }

    // If reached here, all words have been successfully placed
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Direction;
    use crate::grid::SquareContent::{Empty, Word};

    #[test]
    fn new_errors_on_no_words() {
        assert!(matches!(
            Wordsearch::new(vec![], vec![Direction::Right], 3, 3, 42),
            Err(GenerateError::NoWords),
        ));
    }

    #[test]
    fn new_errors_with_too_long_word() {
        let long = "long".to_string();
        assert!(matches!(
            Wordsearch::new(vec![long], vec![Direction::Right, Direction::Down], 3, 3, 42),
            Err(GenerateError::WordTooLong { word }) if word == "long"
        ));
    }

    #[test]
    fn new_errors_with_empty_word() {
        assert!(matches!(
            Wordsearch::new(vec!["".to_string()], vec![Direction::Right], 3, 3, 42),
            Err(GenerateError::WordContainsNoUsableCharacters { word }) if word.is_empty(),
        ));
    }

    #[test]
    fn new_errors_with_normalised_empty_word() {
        assert!(matches!(
            Wordsearch::new(vec!["__".to_string()], vec![Direction::Right], 3, 3, 42),
            Err(GenerateError::WordContainsNoUsableCharacters { word }) if word == "__",
        ));
    }

    #[test]
    fn new_errors_with_duplicate_words() {
        assert!(matches!(
            Wordsearch::new(
                vec!["aaa".to_string(), "aaa".to_string()],
                vec![Direction::Right],
                3,
                3,
                42,
            ),
            Err(GenerateError::DuplicateWord { .. }),
        ));
    }

    #[test]
    fn new_errors_with_duplicate_normalised_words() {
        assert!(matches!(
            Wordsearch::new(
                vec!["aaa".to_string(), "a-a*a!".to_string()],
                vec![Direction::Right],
                3,
                3,
                42,
            ),
            Err(GenerateError::DuplicateWord { .. }),
        ));
    }

    #[test]
    fn new_errors_on_no_directions() {
        assert!(matches!(
            Wordsearch::new(vec!["aaa".to_string(), "bbb".to_string()], vec![], 3, 3, 42),
            Err(GenerateError::NoDirections),
        ));
    }

    #[test]
    fn backtracking_places_previous_word_correctly() {
        let mut grid = Grid::new(3, 3).unwrap();
        let words = ["aaa", "bbb"];
        // By placing aaa on diagonal, bbb cannot fit anywhere
        // Second placement in single row allows fitting bbb on another row
        let placements = vec![
            vec![
                Placement::new(0, Direction::RightDown),
                Placement::new(0, Direction::Right),
            ],
            vec![
                Placement::new(0, Direction::Right),
                Placement::new(3, Direction::Right),
                Placement::new(6, Direction::Right),
            ],
        ];

        fit_words(&mut grid, &words, &placements).unwrap();

        assert_eq!(
            grid.squares,
            vec![
                Word('a'),
                Word('a'),
                Word('a'),
                Word('b'),
                Word('b'),
                Word('b'),
                Empty,
                Empty,
                Empty,
            ],
        );
    }

    #[test]
    fn backtracking_can_retreat_across_two_words() {
        let mut grid = Grid::new(3, 3).unwrap();
        let words = ["aaa", "bbb", "ccc"];
        let placements = vec![
            vec![
                Placement::new(0, Direction::Right),
                Placement::new(6, Direction::Right),
            ],
            vec![
                Placement::new(3, Direction::Right),
                Placement::new(6, Direction::Right),
            ],
            vec![Placement::new(0, Direction::Right)],
        ];

        // With aaa on the top row, neither placement of bbb leaves room for ccc.
        // The solver must retry aaa on the bottom row, then retry bbb from its
        // first placement rather than its exhausted second placement.
        fit_words(&mut grid, &words, &placements).unwrap();

        assert_eq!(
            grid.squares,
            vec![
                Word('c'),
                Word('c'),
                Word('c'),
                Word('b'),
                Word('b'),
                Word('b'),
                Word('a'),
                Word('a'),
                Word('a'),
            ],
        );
    }

    #[test]
    fn crossed_words_place_correctly() {
        let mut grid = Grid::new(3, 3).unwrap();
        let words = ["cat", "bar"];
        let placements = vec![
            vec![
                Placement::new(0, Direction::Right),
                Placement::new(3, Direction::Right),
                Placement::new(6, Direction::Right),
            ],
            vec![
                Placement::new(0, Direction::Left),
                Placement::new(1, Direction::Left),
                Placement::new(2, Direction::Left),
            ],
        ];

        assert!(fit_words(&mut grid, &words, &placements).is_ok());
    }

    #[test]
    fn new_normalises_grid_but_preserves_word_list() {
        let puzzle =
            Wordsearch::new(vec!["CAT".to_string()], vec![Direction::Right], 3, 1, 42).unwrap();

        assert_eq!(puzzle.grid.squares, vec![Word('c'), Word('a'), Word('t')]);
        assert_eq!(puzzle.to_string(), "c a t\n\nCAT");
    }

    #[test]
    fn returns_error_for_impossible_placements() {
        let mut grid = Grid::new(3, 3).unwrap();
        let words = ["aaa", "bbb"];
        let placements = vec![
            vec![
                Placement::new(0, Direction::Right),
                Placement::new(3, Direction::Right),
                Placement::new(6, Direction::Right),
                Placement::new(0, Direction::RightDown),
            ],
            vec![
                Placement::new(0, Direction::Down),
                Placement::new(1, Direction::Down),
                Placement::new(2, Direction::Down),
            ],
        ];

        assert_eq!(
            fit_words(&mut grid, &words, &placements),
            Err(FitWordsError)
        );
        assert_eq!(grid.squares, vec![Empty; 9]);
    }

    // helper function for testing placements
    fn placed_letters(wordsearch: &Wordsearch) -> Vec<Option<char>> {
        wordsearch
            .grid
            .squares
            .iter()
            .map(|square| match square {
                Word(ch) => Some(*ch),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn same_seed_reproduces_complete_puzzle() {
        let generate = |seed| {
            Wordsearch::new(
                vec!["cat".to_string(), "dog".to_string()],
                vec![Direction::Right, Direction::Down],
                6,
                6,
                seed,
            )
            .unwrap()
        };

        let first = generate(42);
        let replay = generate(42);
        assert_eq!(first.grid.squares, replay.grid.squares);
        assert_eq!(first.to_string(), replay.to_string());
        assert_ne!(first.grid.squares, generate(43).grid.squares);
    }

    #[test]
    fn seed_controls_placement_order() {
        let candidates = |seed| {
            shuffled_word_placements(
                1,
                16,
                vec![Direction::Right, Direction::Down],
                &mut generation_rng(seed, 0),
            )
        };
        assert_eq!(candidates(42), candidates(42));
        assert_ne!(candidates(42), candidates(43));
    }

    #[test]
    fn seed_controls_filler() {
        let fill = |seed| {
            let mut grid = Grid::new(8, 8).unwrap();
            grid.fill_empty(&mut generation_rng(seed, 1));
            grid.squares
        };
        assert_eq!(fill(42), fill(42));
        assert_ne!(fill(42), fill(43));
    }

    #[test]
    fn duplicate_directions_do_not_change_placements() {
        let words = vec!["hello".to_string()];

        let unique = Wordsearch::new(
            words.clone(),
            vec![Direction::Right, Direction::Down],
            5,
            5,
            42,
        )
        .unwrap();
        let duplicated = Wordsearch::new(
            words.clone(),
            vec![
                Direction::Down,
                Direction::Right,
                Direction::Down,
                Direction::Right,
            ],
            5,
            5,
            42,
        )
        .unwrap();

        assert_eq!(placed_letters(&unique), placed_letters(&duplicated));
    }
}
