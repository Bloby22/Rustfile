<div align="center">

<img src="assets/icon.png" alt="Rustfile icon" width="128" height="128" />

# Rustfile

**A simple task runner that reads a `Rustfile`**

Makefile-like tasks, dependencies and variables.
No TOML, no YAML, just tasks and commands.

[![Rust](https://img.shields.io/badge/Rust-2024-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

</div>

---

## Example

```text
NAME = world

# Say hello
hello:
    echo hello $NAME

# Build after saying hello
build: hello
    cargo build --release
```

```bash
rustfile          # run the first task
rustfile build    # run build and its dependencies
rustfile --list   # list available tasks
```

## Features

- 📄 File named `Rustfile`, no extension
- 🔗 Task dependencies, each task runs at most once
- 🔤 Variables with `$NAME` and `${NAME}` expansion
- 🪟 Windows (`cmd`) and Unix (`sh`) support
- 🎨 Colored output

## Install

```bash
cargo install --git https://github.com/Bloby22/Rustfile
```

## Documentation

- [Usage](docs/usage.md)
- [Format](docs/format.md)
- [Examples](examples/)

## License

[MIT](LICENSE)
