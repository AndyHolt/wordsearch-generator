use clap::Parser;
use wordsearch_core::Wordsearch;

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

    let wordsearch = Wordsearch::new(my_words, 10, 10);

    print!("{}", wordsearch);
}
