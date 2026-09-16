use core::fmt;
use itertools::Itertools;
use std::cmp::Reverse;

use crate::grid::{Direction, Grid, Mark};
use crate::placements::shuffled_word_placements;
use crate::words::normalise_word;

pub struct Wordsearch {
    grid: Grid,
    words: Vec<String>,
}

impl Wordsearch {
    pub(crate) fn new(words: Vec<String>, width: usize, height: usize) -> Self {
        let mut grid = Grid::new(width, height);

        // Normalise words for use in grid. But keep exact input for word list
        let normalised_words: Vec<String> = words.iter().map(|w| normalise_word(w)).collect();

        // sort words by length
        let mut words_by_length: Vec<&str> = normalised_words.iter().map(String::as_str).collect();
        words_by_length.sort_unstable_by_key(|w| Reverse(w.chars().count()));

        // todo - make directions a config parameter (function argument here)
        let directions = vec![Direction::Right, Direction::Down, Direction::RightDown];
        // todo - favour placing words crossing other words
        let word_placements = shuffled_word_placements(words.len(), grid.squares.len(), directions);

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

// todo - implement tests
