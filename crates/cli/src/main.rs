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
    #[arg(long = "direction", value_delimiter = ',', default_values = ["right", "down"])]
    directions: Vec<CliDirection>,
    /// Seed used to reproduce the puzzle (including filler letters).
    #[arg(long, default_value_t = 42)]
    seed: u64,
}

fn main() {
    env_logger::init();

    let cli = Cli::parse();

    let directions: Vec<Direction> = cli.directions.into_iter().map(Into::into).collect();

    let wordsearch = Wordsearch::new(cli.words, directions, cli.width, cli.height, cli.seed)
        .expect("couldn't create wordsearch");

    print!("{}", wordsearch);
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum CliDirection {
    Right,
    Down,
    Up,
    Left,
    #[value(alias = "rightdown")]
    RightDown,
    #[value(alias = "rightup")]
    RightUp,
    #[value(alias = "leftdown")]
    LeftDown,
    #[value(alias = "leftup")]
    LeftUp,
}

impl From<CliDirection> for Direction {
    fn from(value: CliDirection) -> Self {
        match value {
            CliDirection::Right => Direction::Right,
            CliDirection::Down => Direction::Down,
            CliDirection::Up => Direction::Up,
            CliDirection::Left => Direction::Left,
            CliDirection::RightDown => Direction::RightDown,
            CliDirection::RightUp => Direction::RightUp,
            CliDirection::LeftDown => Direction::LeftDown,
            CliDirection::LeftUp => Direction::LeftUp,
        }
    }
}
