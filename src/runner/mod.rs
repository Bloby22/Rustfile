//! Task execution.

pub mod env;
pub mod exec;

use anyhow::{Context, Result};
use colored::Colorize;
use std::collections::HashSet;

use crate::config::Rustfile;

/// Run a task and its dependencies, each at most once.
pub fn run_task(file: &Rustfile, name: &str) -> Result<()> {
    let mut done = HashSet::new();
    run_inner(file, name, &mut done)
}

fn run_inner(file: &Rustfile, name: &str, done: &mut HashSet<String>) -> Result<()> {
    if done.contains(name) {
        return Ok(());
    }
    let task = file
        .task(name)
        .with_context(|| format!("task not found: {name}"))?;
    for dependency in &task.dependencies {
        run_inner(file, dependency, done)?;
    }
    println!("{} {}", "Running".green().bold(), task.name.bold());
    for command in &task.commands {
        println!("{} {}", ">".cyan(), command);
        exec::run(command, &file.env)?;
    }
    done.insert(name.to_string());
    Ok(())
}
