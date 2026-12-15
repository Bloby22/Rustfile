use anyhow::{Context, Result};
use std::process::{Command, Stdio};

pub fn run(command: &str) -> Result<()> {
    let status = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", command])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
    } else {
        Command::new("sh")
            .args(["-c", command])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
    }
    .with_context(|| format!("failed to run: {command}"))?;

    if !status.success() {
        anyhow::bail!("command failed with {status}: {command}");
    }
    Ok(())
}
