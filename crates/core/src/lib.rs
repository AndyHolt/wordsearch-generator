use wordsearch::Wordsearch;

pub(crate) mod filler;
pub(crate) mod grid;
pub(crate) mod placements;
pub(crate) mod words;
pub mod wordsearch;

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
