use medman::app::App;
use std::process::ExitCode;

fn main() -> ExitCode {
    App::init().run()
}
