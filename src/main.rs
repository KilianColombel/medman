use medman::app::{
    cli::{CliArguments, display_result},
    run,
};
use medman::error::AppError;

fn main() {
    let args = CliArguments::new();
    match &args.command {
        Some(command) => match run(command) {
            Ok(result) => display_result(&result),
            Err(AppError::NotImplemented) => {
                eprintln!("{} not implemented yet", command.name());
                std::process::exit(1);
            }
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        },
        None => println!("Interactive interface not implemented yet"),
    }
}
