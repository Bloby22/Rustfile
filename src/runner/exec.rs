//! Running shell commands for tasks.

use anyhow::{Context, Result};
use std::process::{Command, Stdio};

use super::env::Env;

/// Run one shell command, inheriting the terminal.
/// Uses `cmd /C` on Windows and `sh -c` elsewhere.
pub fn run(command: &str, env: &Env) -> Result<()> {
    let expanded = env.expand(command);
    let mut cmd = if cfg!(target_os = "windows") {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", &expanded]);
        cmd
    } else {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", &expanded]);
        cmd
    };
    env.apply(&mut cmd);
    let status = cmd
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| format!("failed to run: {expanded}"))?;

    if !status.success() {
        anyhow::bail!("command failed with {status}: {expanded}");
    }
    Ok(())
}
