use rand::Rng;
use rand::seq::IndexedRandom;

const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

pub(crate) fn random_letter(rng: &mut impl Rng) -> char {
    *LETTERS.choose(rng).unwrap() as char
}
