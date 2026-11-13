use medman::app::{cli::CliArguments, Commands};
use medman::scan::scan;

fn main() {
    let args = CliArguments::new();
    println!("{:?}", args);

    match &args.command {
        Some(Commands::Scan { path }) => {
            let catalog = scan(path.as_ref().unwrap().as_path());
            for music_file in catalog.music {
                println!("{:?}", music_file);
            }
        }
        Some(_) => eprintln!("this command not implemented yet"),
        None => {} // exec tui
    }
}
