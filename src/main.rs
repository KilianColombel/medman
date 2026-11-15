use medman::app::{App, cli, tui};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = cli::CliArguments::new();
    let mut app = App::init();

    match args.command.as_ref() {
        Some(command) => cli::run(&mut app, command),
        None => tui::run(&mut app),
    }
}
