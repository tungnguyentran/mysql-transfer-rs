mod cli;
mod render;

use clap::Parser;

fn main() {
    let _cli = cli::Cli::parse();
    // Command dispatch is implemented in Task 16.
}
