use clap::Parser;
use wordsearch_core::{Direction, Wordsearch};

#[derive(Parser)]
#[command(version, about)]
struct Cli {}

fn main() {
    env_logger::init();

    // let cli = Cli::parse();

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

    let directions = vec![Direction::Right, Direction::Down, Direction::RightDown];

    let wordsearch =
        Wordsearch::new(my_words, directions, 10, 10).expect("couldn't create wordsearch");

    print!("{}", wordsearch);
}
