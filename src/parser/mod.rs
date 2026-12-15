//! Parser for the Rustfile format.

pub mod toml;
pub mod validate;

use anyhow::{Context, Result};
use std::path::Path;

use crate::config::{Rustfile, Task};

/// Parse a Rustfile from a string.
pub fn parse(input: &str) -> Result<Rustfile> {
    let mut file = Rustfile::default();
    let mut current: Option<Task> = None;
    let mut pending_description: Option<String> = None;

    for (index, raw_line) in input.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim_end();

        // Indented lines are commands of the current task.
        if line.starts_with(' ') || line.starts_with('\t') {
            let command = line.trim();
            if command.is_empty() || command.starts_with('#') {
                continue;
            }
            let task = current
                .as_mut()
                .with_context(|| format!("line {line_number}: command outside a task"))?;
            task.commands.push(command.to_string());
            continue;
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            pending_description = Some(comment.trim().to_string());
            continue;
        }

        // A new task or variable ends the previous task.
        if let Some(task) = current.take() {
            file.tasks.push(task);
        }

        if toml::is_assignment(line) {
            let (name, value) = toml::parse_assignment(line)
                .with_context(|| format!("line {line_number}: invalid assignment"))?;
            file.env.set(name, value);
            pending_description = None;
            continue;
        }

        let (name, dependencies) = toml::parse_header(line)
            .with_context(|| format!("line {line_number}: expected a task or assignment"))?;
        let mut task = Task::new(name);
        task.dependencies = dependencies;
        task.description = pending_description.take();
        current = Some(task);
    }

    if let Some(task) = current.take() {
        file.tasks.push(task);
    }
    validate::validate(&file)?;
    Ok(file)
}

/// Read and parse a Rustfile from disk.
pub fn parse_file(path: &Path) -> Result<Rustfile> {
    let input = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    parse(&input)
}
