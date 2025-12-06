use clap::Parser;
use std::path::PathBuf;

mod file_io;

use file_io::read_chapters;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Config {
    #[arg(short, long)]
    input_dir: PathBuf,
}

fn main() {
    let config = Config::parse();

    match read_chapters(&config.input_dir) {
        Ok(paths) => {
            println!("--- MangaMerge Configs ---");
            println!(" Input Directory: {:?}", config.input_dir);
            println!(
                "Succefully found {} potential chapter directories:",
                paths.len()
            );

            for path in paths {
                println!(" - {:?}", path);
            }
        }
        Err(e) => {
            eprintln!("Error running MangaMerge: {}", e);
            std::process::exit(1);
        }
    }
}
