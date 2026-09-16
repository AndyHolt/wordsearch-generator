pub(crate) fn normalise_word(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
