use clap::{Parser, Subcommand};

mod examples;

#[derive(Parser)]
#[command(name = "talk-examples")]
#[command(about = "Run examples for the Data Engineering with Rust talk")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the first example
    Example1,
    /// Run the second example  
    Example2,
    /// Run the third example
    Example3,
    /// List all available examples
    List,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Example1 => {
            println!("Running Example 1...\n");
            examples::example1::run();
        }
        Commands::Example2 => {
            println!("Running Example 2...\n");
            examples::example2::run();
        }
        Commands::Example3 => {
            println!("Running Example 3...\n");
            examples::example3::run();
        }
        Commands::List => {
            println!("Available examples:");
            println!("  example1 - Basic data processing example");
            println!("  example2 - DataFusion query example");
            println!("  example3 - Visualization example");
        }
    }
}
