use super::{Commands, Response};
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

/// Displays an application response in the terminal.
pub fn display_response(response: &Response) {
    match response {
        Response::Result(catalog) => {
            for music_file in &catalog.music {
                println!("{music_file:?}");
            }
        }
        Response::NotImplemented => eprintln!("Command not implemented yet."),
        Response::Error => eprintln!("An error occurred."),
    }
}
