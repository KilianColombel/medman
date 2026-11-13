use medman::app::{cli::{display_response, CliArguments}, run};

fn main() {
    let args = CliArguments::new();
    println!("{:?}", args);

    match &args.command {
        Some(command) => display_response(&run(command)),
        None => {} // exec tui
    }
}
