//! rustfile: a simple task runner that reads a Rustfile.

mod cli;
mod config;
mod parser;
mod runner;

use anyhow::{Result, bail};
use clap::Parser;
use colored::Colorize;

fn main() -> Result<()> {
    let args = cli::Cli::parse();
    let file = parser::parse_file(&args.file)?;

    if args.list {
        for task in &file.tasks {
            match &task.description {
                Some(description) => {
                    println!("{:<16} {}", task.name.bold(), description.dimmed())
                }
                None => println!("{}", task.name.bold()),
            }
        }
        return Ok(());
    }

    let name = match args.task {
        Some(name) => name,
        None => match file.tasks.first() {
            Some(task) => task.name.clone(),
            None => bail!("no tasks defined in {}", args.file.display()),
        },
    };
    runner::run_task(&file, &name)
}
