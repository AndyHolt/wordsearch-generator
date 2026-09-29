use clap::Parser;
use wordsearch_core::{Direction, Wordsearch};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    words: Vec<String>,
    #[arg(short, long, default_value_t = 10)]
    width: usize,
    #[arg(short = 't', long, default_value_t = 10)]
    height: usize,
    /// Seed used to reproduce the puzzle (including filler letters).
    #[arg(long, default_value_t = 42)]
    seed: u64,
}

fn main() {
    env_logger::init();

    let cli = Cli::parse();

    let directions = vec![Direction::Right, Direction::Down, Direction::RightDown];

    let wordsearch = Wordsearch::new(cli.words, directions, cli.width, cli.height, cli.seed)
        .expect("couldn't create wordsearch");

    print!("{}", wordsearch);
}
