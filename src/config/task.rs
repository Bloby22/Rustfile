//! A single task defined in a Rustfile.

/// One named task with its commands and dependencies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// Task name, for example `build`.
    pub name: String,
    /// Names of tasks that must run before this one.
    pub dependencies: Vec<String>,
    /// Shell commands to run, in order.
    pub commands: Vec<String>,
    /// Optional description from a comment above the task.
    pub description: Option<String>,
}

impl Task {
    /// Create an empty task with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            dependencies: Vec::new(),
            commands: Vec::new(),
            description: None,
        }
    }
}
