//! Validation of a parsed Rustfile.

use anyhow::{Result, bail};
use std::collections::HashSet;

use crate::config::Rustfile;

/// Check for duplicate tasks and unknown dependencies.
pub fn validate(file: &Rustfile) -> Result<()> {
    let mut seen = HashSet::new();
    for task in &file.tasks {
        if !seen.insert(task.name.as_str()) {
            bail!("duplicate task: {}", task.name);
        }
    }
    for task in &file.tasks {
        for dependency in &task.dependencies {
            if file.task(dependency).is_none() {
                bail!("task {} depends on unknown task {}", task.name, dependency);
            }
        }
    }
    Ok(())
}
