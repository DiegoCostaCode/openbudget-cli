use clap::{Parser, Subcommand};

#[derive(Subcommand)]
enum Commands {
    Health,
}

#[derive(Parser)]
struct Cli {
    #[arg(
        short,
        long,
        global = true,
        default_value = "https://openbudgetapp.com.br/api"
    )]
    base_url: String,

    #[command(subcommand)]
    command: Commands,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Health => println!("True"),
    }
}
