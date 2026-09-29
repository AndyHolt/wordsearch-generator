use anyhow::Context;
use clap::Parser;
use std::fs::read_to_string;
use std::path::PathBuf;
use wordsearch_core::{Direction, Wordsearch};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    words: Vec<String>,
    /// File containing words (one per line)
    #[arg(short, long, conflicts_with = "words")]
    file: Option<PathBuf>,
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

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let cli = Cli::parse();

    let words: Vec<String> = match cli.file {
        Some(path) => {
            let contents = read_to_string(&path)
                .with_context(|| format!("reading word file {}", path.display()))?;
            contents
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect()
        }
        None => cli.words,
    };

    let directions: Vec<Direction> = cli.directions.into_iter().map(Into::into).collect();

    let wordsearch = Wordsearch::new(words, directions, cli.width, cli.height, cli.seed)?;

    print!("{wordsearch}");

    Ok(())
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
