use std::{fs::File, path::PathBuf};

use clap::{Parser, command};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The file path (relative, absolute)
    #[arg(short, long)]
    file: PathBuf,

    /// The line in the file of the http request you wish to execute
    #[arg(short, long)]
    line: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let file = File::open(args.file)?;

    dbg!(reqwest::blocking::get("https://www.example.com")?.text()?);
    println!("http {:?} {}", file, args.line);

    Ok(())
}
