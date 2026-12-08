# General Programming Examples

This directory contains small Rust programs built for additional practice while
working on the comparative language study.  The examples allowed me to experiment with Rust syntax, Cargo, type declarations, type inference, values, input handling, and compiler diagnostics before applying those ideas to the required work.

## Contents

- `my_first_project` - a minimal Cargo application that prints a greeting.
- `guessing_game` - a command-line guessing game using random-number
  generation and standard input.
- `types_and_values` - small, focused examples for booleans, characters,
  floating-point values, inferred types, incompatible assignments, and integer
  overflow.

The `incompatible_assignment` and `deliberate_overflow` examples are included
to explore failure behavior. They may fail to compile or run successfully by
design; they are not broken versions of the required project.

## Requirements

Install the Rust toolchain, including Cargo. The examples use Rust edition 2024.
The guessing game also downloads its `rand` dependency the first time it is
built, so an internet connection may be needed for that crate's initial build.

## Usage

Run commands from this directory, or substitute the path to an individual
example:

```text
cd guessing_game
cargo run
```

For an example without external dependencies:

```text
cd types_and_values/boolean_type
cargo run
```

Useful Cargo commands include:

```text
cargo check
cargo build
cargo run
```

Each subdirectory containing a `Cargo.toml` is an independent Cargo package.
Read the corresponding `src/main.rs` to see what the example demonstrates and
to identify any intentionally invalid code before running it.
