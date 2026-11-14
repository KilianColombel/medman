use medman::app::{
    cli::{CliArguments, display_result},
    run,
};

fn main() {
    let args = CliArguments::new();
    match &args.command {
        Some(command) => match run(command) {
            Ok(result) => display_result(&result),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        },
        None => {} // exec tui
    }
}
