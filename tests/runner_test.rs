//! Runner behaviour tests.

use std::process::Command;

#[test]
fn expands_variables() {
    let dir = std::env::temp_dir().join("rustfile-test-expand");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("Rustfile");
    std::fs::write(&path, "NAME = world\n\nhello:\n    echo hello $NAME\n")
        .expect("write Rustfile");
    let output = Command::new(env!("CARGO_BIN_EXE_rustfile"))
        .args(["hello", "--file", path.to_str().expect("utf8 path")])
        .output()
        .expect("run rustfile");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("hello world"));
}
