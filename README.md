# Comparative Language Study: Rust Programs and Documentation

## Overview

The project investigates the Rust programming language through three connected parts:

1. A feature examples directory that demonstrates individual Rust language features.
2. A common word-frequency program that can be compared with implementations in C++ or Python.
3. A language-strength program that shows Rust's support for explicit error handling, ownership, borrowing, and parallel processing.

The documentation found in the individual program directories explains each program's purpose. Each will cover build and run commands, sample input and output, Rust features, design decisions, comparisons with C++ or Python, development challenges, and the useful language features learned.

## AI Use Statement

AI was used throughout this project as a Rust tutor and coding companion. It helped explain concepts from the Rust Reference, suggest code and pseudocode, and troubleshoot errors as the programs were developed in stages. It also helped reinforce key topics such as ownership, borrowing, `Result`, `Option`, and safe concurrency. I wrote and tested the programs, evaluated the suggestions, and made the final decisions about their design and implementation.

## Program Documentation

### 1. Feature Examples

These are small Rust examples which demonstrate individual language features such as aownership, borrowing, closures, pattern matching, error handling, reference counting, sharing, and polymorphism.

[Read the feature-examples documentation](programs/feature-examples/README.md)

Source code:

[View the feature-examples program](programs/feature-examples/)

### 2. Common Comparison Program

This is a Rust word-frequency analyzer that reads a text file, tokenizes and normalizes words, counts word frequencies, calculates statistics, and prints a report.

[Read the common-comparison documentation](programs/common-comparison/README.md)

Source code:

[View the common-comparison program](programs/common-comparison/)

### 3. Language Strength Program

A Rust log-file analyzer that investigates structured parsing, `Result`, borrowed data, error handling, and concurrent processing of multiple files.

[Read the language-strength documentation](programs/language-strength/README.md)

Source code:

[View the language-strength program](programs/language-strength/)

## Study Documentation

Along development, experiment notebooks were maintained to record process, make predictions, test evidence, revising code, and make observations that support the final program documentation.

- [Feature-example notebooks](experiment_documentation/feature-examples/)
- [Common-comparison notebook](experiment_documentation/common-comparison-program/notebook.md)
- [Language-strength notebook](experiment_documentation/language-strength-program/notebook.md)
- [Language-strength benchmark notes](experiment_documentation/language-strength-program/benchmark_test.md)
- [Program documentation template](program-documentation-template.md)

## Repository Organization

```text
comparative-language-study/
├── README.md
├── program-documentation-template.md
├── programs/
│   ├── feature-examples/
│   │   ├── README.md
│   │   └── examples/
│   ├── common-comparison/
│   │   ├── README.md
│   │   ├── src/
│   │   └── input/
│   └── language-strength/
│       ├── README.md
│       ├── src/
│       └── input/
└── experiment_documentation/
    ├── feature-examples/
    ├── common-comparison-program/
    └── language-strength-program/
```

## Running the Programs

Each program has its own `Cargo.toml` file and should be built from its own directory.

Example:

```bash
cd programs/common-comparison
cargo build
cargo test
cargo run -- input/sample.txt
```

For the other programs, see their internal README files for exact commands and sample inputs.
