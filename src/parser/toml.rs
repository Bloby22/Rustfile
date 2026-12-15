//! Line-based parsing helpers for the Rustfile format.
//!
//! The format is Makefile-like, not TOML:
//!
//! ```text
//! NAME = value
//!
//! # Description of the task
//! build: check test
//!     cargo build --release
//! ```

/// Returns true for a variable assignment line like `NAME = value`.
pub fn is_assignment(line: &str) -> bool {
    let Some((name, _)) = line.split_once('=') else {
        return false;
    };
    let name = name.trim();
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Split an assignment into name and value.
pub fn parse_assignment(line: &str) -> Option<(String, String)> {
    let (name, value) = line.split_once('=')?;
    Some((name.trim().to_string(), value.trim().to_string()))
}

/// Split a task header like `build: check test` into
/// the task name and its dependencies.
pub fn parse_header(line: &str) -> Option<(String, Vec<String>)> {
    let (name, rest) = line.split_once(':')?;
    let name = name.trim();
    if name.is_empty() || name.contains(char::is_whitespace) {
        return None;
    }
    let dependencies = rest.split_whitespace().map(str::to_string).collect();
    Some((name.to_string(), dependencies))
}
