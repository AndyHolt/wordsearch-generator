use rand::seq::IndexedRandom;

const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

pub(crate) fn random_letter() -> char {
    *LETTERS.choose(&mut rand::rng()).unwrap() as char
}
