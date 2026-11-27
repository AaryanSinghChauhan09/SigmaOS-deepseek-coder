#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-deepseek-coder", about = "SigmaOS deepseek-coder manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List => println!("{}: no entries configured.", "sigmaos-deepseek-coder"),
        Commands::Status => println!("{}: ready.", "sigmaos-deepseek-coder"),
    }
}
