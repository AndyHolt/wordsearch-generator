// todo - placements imports Direction from grid, but grid uses placements! Resolve circularity.
use crate::grid::Direction;
use itertools::Itertools;
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Placement {
    start: usize,
    direction: Direction,
}

impl Placement {
    pub(crate) const fn new(start: usize, direction: Direction) -> Self {
        Placement { start, direction }
    }

    pub(crate) fn start(&self) -> usize {
        self.start
    }
    pub(crate) fn direction(&self) -> Direction {
        self.direction
    }
}

pub(crate) fn shuffled_word_placements(
    n_words: usize,
    n_squares: usize,
    directions: Vec<Direction>,
) -> Vec<Vec<Placement>> {
    let all_placements: Vec<Placement> = (0..n_squares)
        .cartesian_product(directions.iter().copied())
        .map(|(start, direction)| Placement::new(start, direction))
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
