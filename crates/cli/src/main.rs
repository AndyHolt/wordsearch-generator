use clap::Parser;
use wordsearch_core::run;

#[derive(Parser)]
#[command(version, about)]
struct Cli {}

fn main() {
    env_logger::init();

    // let cli = Cli::parse();

    run()
}
