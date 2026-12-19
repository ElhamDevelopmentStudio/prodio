use std::collections::HashSet;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use prodio_core::{
    export_m4b, process_inbox_once, scan_paths, AudioProcessingOptions, ExportFormat,
    ExportRequest, MultiExportProfile, Project, SidecarOptions, WatchRule,
};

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
    /// Scan folders, audio files, or .zip archives and print pre-flight JSON report
    Scan { paths: Vec<PathBuf> },
    /// Pack a .abproj project's first book to chapterized M4B
    Pack {
        project: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Process an Inbox watch folder once into Outbox
    Watch {
        #[arg(long)]
        inbox: PathBuf,
        #[arg(long)]
        outbox: PathBuf,
    },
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
        Commands::Scan { paths } => {
            let report = scan_paths(&paths)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Commands::Pack { project, out } => {
            let proj = Project::load_from_path(&project)?;
            let book = proj
                .books
                .first()
                .ok_or_else(|| anyhow::anyhow!("Project contains no books to pack"))?;
            let req = ExportRequest {
                sources: book
                    .sources
                    .iter()
                    .map(|s| PathBuf::from(&s.path))
                    .collect(),
                chapters: book.chapters.clone(),
                metadata: book.metadata.clone(),
                format: ExportFormat::M4b,
                output_path: out,
                audio: AudioProcessingOptions::default(),
                bitrate_kbps: Some(96),
            };
            let res = export_m4b(&req, |_| {})?;
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        Commands::Watch { inbox, outbox } => {
            let rule = WatchRule {
                id: "cli-watch".to_string(),
                name: "CLI Watch".to_string(),
                inbox_dir: inbox,
                outbox_dir: outbox,
                enabled: true,
                settle_delay_ms: 0,
                metadata_profile: None,
                export_profile: MultiExportProfile {
                    name: "Default M4B".to_string(),
                    formats: vec![ExportFormat::M4b],
                    zip_split_mp3: false,
                    bitrate_kbps: Some(96),
                    sidecars: SidecarOptions {
                        chapters_txt: false,
                        cue_sheet: false,
                        metadata_json: true,
                        cover_jpg: false,
                    },
                },
                audio: AudioProcessingOptions::default(),
            };
            let mut processed = HashSet::new();
            let runs = process_inbox_once(&rule, &mut processed)?;
            println!("{}", serde_json::to_string_pretty(&runs)?);
        }
    }
    Ok(())
}
