use core::fmt;
use itertools::Itertools;
use std::cmp::Reverse;

use crate::grid::{Direction, Grid, Mark};
use crate::placements::{Placement, shuffled_word_placements};
use crate::words::normalise_word;

pub struct Wordsearch {
    grid: Grid,
    words: Vec<String>,
}

impl Wordsearch {
    pub fn new(
        words: Vec<String>,
        directions: Vec<Direction>,
        width: usize,
        height: usize,
    ) -> Result<Self, FitWordsError> {
        let mut grid = Grid::new(width, height);

        // Normalise words for use in grid. But keep exact input for word list
        let normalised_words: Vec<String> = words.iter().map(|w| normalise_word(w)).collect();

        // sort words by length
        let mut words_by_length: Vec<&str> = normalised_words.iter().map(String::as_str).collect();
        words_by_length.sort_unstable_by_key(|w| Reverse(w.chars().count()));

        // todo - favour placing words crossing other words
        let word_placements = shuffled_word_placements(words.len(), grid.squares.len(), directions);

        fit_words(&mut grid, &words_by_length, &word_placements)?;

        // todo - fill empty grid squares with letters
        // level 1: plain random sampling of letters
        // level 2: sample based on english letter frequencies
        // level 3: sample based on word list frequencies, and english letter frequencies
        // level 4: place bigrams, not just single letters
        // (maybe allow custom behaviour for different difficulty levels?)
        grid.fill_empty();

        Ok(Self { grid, words })
    }
}

impl fmt::Display for Wordsearch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.grid)?;
        write!(f, "\n\n{}", self.words.iter().format("\n"))?;
        Ok(())
    }
}

#[derive(Debug)]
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

// todo - implement tests
