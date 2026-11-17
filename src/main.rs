use medman::app::App;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut app = App::init();
    app.run()
}
