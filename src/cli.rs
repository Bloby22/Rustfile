//! Command line interface.

use clap::Parser;
use std::path::PathBuf;

/// A simple task runner that reads a Rustfile.
#[derive(Debug, Parser)]
#[command(name = "rustfile", version, about)]
pub struct Cli {
    /// Task to run. Defaults to the first task.
    pub task: Option<String>,

    /// List available tasks instead of running one.
    #[arg(short, long)]
    pub list: bool,

    /// Path to the Rustfile.
    #[arg(short, long, default_value = "Rustfile")]
    pub file: PathBuf,
}
