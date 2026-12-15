use std::collections::HashMap;

/// Environment variables defined in the Rustfile,
/// with fallback to the system environment.
#[derive(Debug, Default, Clone)]
pub struct Env {
    vars: HashMap<String, String>,
}

impl Env {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a variable from the Rustfile.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.vars.insert(key.into(), value.into());
    }

    /// Get a variable, checking the Rustfile first,
    /// then the system environment.
    pub fn get(&self, key: &str) -> Option<String> {
        self.vars
            .get(key)
            .cloned()
            .or_else(|| std::env::var(key).ok())
    }

    /// Expand `$VAR` and `${VAR}` references in a string.
    /// Unknown variables expand to an empty string.
    pub fn expand(&self, input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '$' {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    let name: String = chars.by_ref().take_while(|&ch| ch != '}').collect();
                    if let Some(value) = self.get(&name) {
                        out.push_str(&value);
                    }
                    continue;
                }
                let name: String = chars
                    .by_ref()
                    .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
                    .collect();
                if name.is_empty() {
                    out.push('$');
                } else if let Some(value) = self.get(&name) {
                    out.push_str(&value);
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    /// Apply all Rustfile variables to a child process.
    pub fn apply(&self, command: &mut std::process::Command) {
        for (key, value) in &self.vars {
            command.env(key, value);
        }
    }
}
