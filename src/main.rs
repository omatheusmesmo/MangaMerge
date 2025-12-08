use clap::Parser;
use std::path::{Path, PathBuf};

mod file_io;
mod processing;

use file_io::read_chapters;
use processing::{merge_chapters, sort_chapters};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Config {
    #[arg(short, long)]
    input_dir: PathBuf,
}

fn get_output_path(input_dir: &Path) -> PathBuf {
    input_dir.join("merged_chapters")
}

fn main() {
    let config = Config::parse();

    let output_dir = get_output_path(&config.input_dir);

    match read_chapters(&config.input_dir) {
        Ok(paths) => {
            let sorted_chapters = sort_chapters(paths);

            println!("--- MangaMerge Configs ---");
            println!(" Input Directory: {:?}", config.input_dir);
            println!(" Output Directory: {:?}", output_dir);
            println!(
                "Successfully found and sorted {} chapter files:",
                sorted_chapters.len()
            );

            match merge_chapters(sorted_chapters, &output_dir) {
                Ok(volumes) => {
                    println!("Successfully created {} volumes:", volumes.len());
                    for volume in &volumes {
                        println!("  - {}", volume.display());
                    }
                }
                Err(e) => {
                    eprintln!("FATAL ERROR during merge: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Error running MangaMerge: {}", e);
            std::process::exit(1);
        }
    }
}
