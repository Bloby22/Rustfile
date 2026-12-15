//! Configuration types for Rustfile tasks.

pub mod task;

pub use task::Task;

use crate::runner::env::Env;

/// A parsed Rustfile: tasks plus environment variables.
#[derive(Debug, Default)]
pub struct Rustfile {
    /// Tasks by name, in definition order.
    pub tasks: Vec<Task>,
    /// Variables defined with `NAME = value`.
    pub env: Env,
}

impl Rustfile {
    /// Find a task by name.
    pub fn task(&self, name: &str) -> Option<&Task> {
        self.tasks.iter().find(|task| task.name == name)
    }
}
