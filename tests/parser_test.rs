//! Integration tests using the example Rustfiles.

use std::process::Command;

#[test]
fn lists_tasks_from_basic_example() {
    let output = Command::new(env!("CARGO_BIN_EXE_rustfile"))
        .args(["--list", "--file", "examples/basic/Rustfile"])
        .output()
        .expect("run rustfile");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("hello"));
    assert!(stdout.contains("build"));
}

#[test]
fn runs_task_with_dependency() {
    let output = Command::new(env!("CARGO_BIN_EXE_rustfile"))
        .args(["build", "--file", "examples/basic/Rustfile"])
        .output()
        .expect("run rustfile");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Hello from Rustfile"));
    assert!(stdout.contains("Building..."));
}

#[test]
fn unknown_task_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_rustfile"))
        .args(["nope", "--file", "examples/basic/Rustfile"])
        .output()
        .expect("run rustfile");
    assert!(!output.status.success());
}
