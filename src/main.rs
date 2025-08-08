use clap::{Parser, command};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The file path (relative, absolute)
    #[arg(short, long)]
    file: String,

    /// The line in the file of the http request you wish to execute
    #[arg(short, long)]
    line: u64,
}

fn main() {
    let args = Args::parse();

    println!("http {} {}", args.file, args.line);
}
