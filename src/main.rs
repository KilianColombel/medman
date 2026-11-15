use medman::app::{App, cli::CliArguments};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = CliArguments::new();
    let mut app = App::init();
    app.run(&args)
}
