use super::Commands;
use clap::Parser;

#[derive(Debug, Parser)]
pub struct CliArguments {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

impl CliArguments {
    pub fn new() -> CliArguments {
        CliArguments::parse()
    }
}
