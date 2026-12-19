use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use prodio_core::Project;

#[derive(Debug, Parser)]
#[command(name = "prodio", about = "Headless Prodio audiobook packaging CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize a new non-destructive .abproj project file
    Init {
        #[arg(long)]
        name: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Inspect an existing .abproj project file as JSON
    Inspect { path: PathBuf },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { name, out } => {
            let project = Project::new(name);
            project.save_to_path(&out)?;
            println!("Created {}", out.display());
        }
        Commands::Inspect { path } => {
            let project = Project::load_from_path(&path)?;
            println!("{}", serde_json::to_string_pretty(&project)?);
        }
    }
    Ok(())
}
