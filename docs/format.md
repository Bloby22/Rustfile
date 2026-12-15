# Rustfile format

The file is named `Rustfile`, with no extension.
The format is Makefile-like, not TOML.

```text
NAME = value

# Description of the task
build: check test
    cargo build --release
    echo built for $NAME
```

- `NAME = value` defines a variable, expanded as `$NAME` or `${NAME}`.
- `task: dep1 dep2` starts a task with dependencies.
- Indented lines are shell commands.
- `#` lines are comments; a comment above a task becomes its description.
