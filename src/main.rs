use medman::app::cli::{CliArguments, Commands};
use medman::scan::scan;

fn main() {
    let args = CliArguments::new();
    println!("{:?}", args);

    match &args.command {
        Some(Commands::Scan { path }) => {
            let music_files = scan(path.as_ref().unwrap().as_path());
            for music_file in music_files {
                println!("{:?}", music_file);
            }
        }
        None => {}
    }

}
