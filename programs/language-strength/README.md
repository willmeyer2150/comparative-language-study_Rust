# Language Strength: Parallel Rust Log-File Analyzer

## 1. Program Overview

### Purpose

I chose to build a Parallel Log-File Analyzer program after learning about Rust command line tools such as `ripgrep` and `fd`. They inspired me to explore how Rust could help with searching and processing files. This is a smaller learning program and it does not attempt to recreate `ripgrep` or `fd`. My analyzer takes one or more log-file paths and summarizes each file by counting valid entries by category and malformed entries. It uses separate worker threads to analyze files, giving me a practical way to study Rust's ownership, borrowing, error handling, and concurrency.

### Program category

- Language-strength coding and exploration.

### Source code

- Main source: [`src/main.rs`](src/main.rs)
- Supporting source: None
- Input files: [`input/`](input/)

### Development notebook

- Notebook: [`notebook.md`](../../experiment_documentation/language-strength-program/notebook.md)
- Related experiment notes: [`benchmark_test.md`](../../experiment_documentation/language-strength-program/benchmark_test.md)

### Current status

- [X] Builds successfully
- [X] Runs successfully
- [X] Unit tests pass
- [X] Sample input/output recorded
- [X] Documentation complete

---

## 2. What the Program Does

The user supplies one or more file paths as command-line arguments. Each nonblank line is treated as a possible log record in this format:

```text
2026-12-06T10:17:11Z|ERROR|connection failed
```

The fields are a timestamp, a category, and a message, separated by vertical bars: `|`. The category must be `INFO`, `WARN`, or `ERROR`. The analyzer reads each file, parses its lines, counts valid records and records by category, counts malformed nonblank lines, and prints a summary for every successful read file.

The program:

1. Collects file paths from the command line and rejects a run with no file paths.
2. Starts one worker thread for each requested file; each worker reads its file and analyzes its contents.
3. Parses each nonblank line and updates a summary per file; blank lines are skipped.
4. Joins the worker threads and prints each resulting summary or reports a read or thread error.

### Problem or question addressed

The practical problem is that large log files are tedious to inspect manually when a user only needs a quick count of common event categories and malformed records. The language question is how Rust's ownership, borrowing, `Result` and thread safety rules shape a file analysis program.

---

## 3. Building and Running the Program

### Requirements

- Rust toolchain: `rustc` and `Cargo`
- No external dependencies

### Build

Run these commands from:

```text
programs/language-strength
```

```bash
cargo build
```

For an optimized build:

```bash
cargo build --release
```

### Run

The program accepts one or more log-file paths:

```bash
cargo run -- input/mixed.log
```

To analyze multiple files:

```bash
cargo run -- input/mixed.log input/empty.log
```

### Run tests

```bash
cargo test
```

The current test suite includes ten unit tests covering valid records, malformed records, empty input, invalid categories, missing fields, and extra fields.

### Optional validation

```bash
cargo check
cargo clippy
```

---

## 4. Input and Output

### Input format

The program accepts one or more log-file paths as command-line arguments.

Example command:

```bash
cargo run -- input/mixed.log
```

Multiple files can be supplied:

```bash
cargo run -- input/mixed.log input/malformed.log input/empty.log
```

Each nonblank line must contain three fields separated by the `|` character:

```text
timestamp|category|message
```

Example input file:

```text
2026-12-06T10:15:22Z|INFO|server started
2026-12-06T10:16:04Z|WARN|slow response
2026-12-06T10:17:11Z|ERROR|connection failed
```

The category must be exactly `INFO`, `WARN`, or `ERROR`.

### Input validation

The program handles input as follows:

- If no file paths are supplied, it prints a usage message.
- One or more file paths are accepted.
- An empty file is valid input and produces a summary with zero entries.
- Blank lines inside a file are skipped.
- A nonblank line with anything other than three fields separated by `|` is counted as malformed.
- A line with a field that is empty or only a whitespace is counted as malformed.
- A line with an unsupported category is counted as malformed.
- If a file cannot be read, the worker prints an error message.
- The current implementation does not validate the timestamp format.
- The current implementation counts malformed lines but does not report their line numbers.

### Sample output

For `input/mixed.log`:

```text
File: input/mixed.log
Total entries: 3
INFO entries: 1
WARN entries: 1
ERROR entries: 1
Malformed entries: 0
```

For `input/malformed.log`:

```text
File: input/malformed.log
Total entries: 2
INFO entries: 1
WARN entries: 1
ERROR entries: 0
Malformed entries: 2
```

For `input/empty.log`:
```text
File: input/empty.log
Total entries: 0
INFO entries: 0
WARN entries: 0
ERROR entries: 0
Malformed entries: 0
```

### Output explanation

For each successfully read file, the program reports:

- The file path
- The total number of valid entries
- The number of `INFO` entries
- The number of `WARN` entries
- The number of `ERROR` entries
- The number of malformed nonblank lines.

If a file cannot be read, the worker reports an error:

```text
Worker could not read 'input/missing.log': No such file or directory (os error 2)
```

The normal file analysis results are expected output. The missing-file message is error output.

---

## 5. Rust Language Features Demonstrated

The program demonstrates Rust features related to data modeling, error handling, borrowing, testing, and concurrent processing.

| Rust feature | Where it appears | What it demonstrates |
|---|---|---|
| Enums | `EntryType` and `ParseError` in `src/main.rs` | Models supported categories and parsing failures as defined alternatives. |
| Structs | `LogEntry` and `FileSummary` in `src/main.rs` | Groups related data into meaningful program types. |
| Borrowing | `LogEntry<'a>` and `analyze_contents()` | Allows parsed text to be used without allocating new strings for each field. |
| Lifetimes | `LogEntry<'a>` and `parse_line()` | Ensures borrowed fields do not outlive the input line they reference. |
| `Result` | `read_file()`, `parse_line()`, and worker threads | Represents successful and failed operations explicitly. |
| Pattern matching | `match` expressions in parsing and thread handling | Handles enum variants and different success or failure cases. |
| Iterators | `contents.lines()` and `fields.iter().any()` | Processes input lines and checks fields concisely. |
| Unit testing | Tests in the `tests` module | Verifies valid input and individual failure cases. |
| Threads | `thread::spawn()` in `main()` | Analyzes separate files using independent worker threads. |
| Ownership transfer | `move` closure in `thread::spawn()` | Transfers each cloned filename into the worker that uses it. |
| Join handles | `handle.join()` in `main()` | Waits for workers and retrieves their results. |
| Safe concurrency design | `FileSummary` returned by each worker | Avoids shared mutable counters by giving each worker its own summary. |
| Nested results | `join()` handling in `main()` | Distinguishes file-reading errors from worker-thread panics. |

The most important language-strength features in this program are borrowing, explicit error handling, ownership transfer, and safe concurrent processing. These elements work together to show how Rust makes data relationships and possible failures visible in the program structure.

---

## 6. Important Design Decision

### Decision

I decided to create one worker thread for each log file supplied to the program. Each worker reads and analyzes one file, then returns a `FileSummary` to the main thread.

### Alternative considered

A sequential design could read and analyze each file one at a time in the main thread. I chose a separate worker thread model because the files can be analyzed independently. This allow me to explore Rust's ownership and concurrency features in a practical manner while performing a file processing task.

Each worker receives ownership of its filename through the `move` closure. It creates its own summary instead of changing shared counters.

### Final Design Choice Effect

This design allows multiple files to be processed concurrently and avoids shared mutable state between workers. The main thread uses `join()` to wait for each worker and collect its result.

The design adds thread management overhead, so it may not improve performance for very small files.

---

## 7. Comparison with C++ or Python

This comparison focuses on error handling and concurrent file processing.

| Topic | Rust implementation | Python comparison |
|---|---|---|
| Error handling | File reading and parsing return `Result` values that the program handles explicitly. | Python would commonly use exceptions such as `FileNotFoundError` and `ValueError` with `try` and `except`. |
| Ownership and concurrency | Each worker takes ownership of its filename and returns its own `FileSummary`. Workers do not share mutable counters. | Python variables do not use Rust's ownership system. A Python implementation would rely on references and would need to manage shared data carefully when using threads. |

### Main comparison

In Rust, `read_file()` and `parse_line()` return `Result` values. The caller must handle either success or failure. In Python, the equivalent program would usually use exceptions and `try`/`except` blocks to handle file reading and parsing errors.

Rust also makes it clear when a filename moves into a worker thread. Each worker returns its own summary, so the workers do not need to change shared counters. Python does have the ability to process files with threads, but it does not check ownership and borrowing rules at compile time.

### Practical consequence

Rust makes errors and the data passed to each worker explicit. Python would likely take less code for basic file processing, but it would not provide the same compile time checks for ownership and borrowing. Python focuses on run time behavior which requires the programmer to manage shared data safely.

---

## 8. Difficulty Encountered

### Challenge #1

The first version of the program accepted only one log file. Reading that file was straightforward because I had already built file input processing in the common language program. However, the language strength program needed to accept one or more file paths.

I changed the argument check so the program would reject a run with no file paths. Since the program name is included in arguments, fewer than two arguments means the user did not provide a file.

```rust
if arguments.len() < 2 {
    eprintln!("Usage: language-strength <log-file> [<log-file> ...]");
    std::process::exit(1);
}
```

I then used a slice to loop over every file path after the program name:

```rust
for filename in &arguments[1..] {
    // Process each supplied file.
}
```

#### What I learned

I learned that argument validation needs to match the program’s input requirements. I also learned that `arguments[1..]` gives me a slice containing all the user supplied file paths, leaving out the program name.

### Challenge #2

The concurrency part of this program was also a challenge because I am new to working with threads. I learned how Rust moves each filename into a worker and how the main thread collects the summaries when the workers finish. I’m still learning how to reason about concurrency, but working through this example helped me understand how Rust’s ownership rules shape concurrent code.

---

## 9. Useful Rust Feature

### Feature

The most useful Rust feature in this program is `Result`.

### Why it was useful

`Result` allows the program to represent both successful and failed operations explicitly. The `read_file()` function can return either the file contents or an I/O error, and `parse_line()` can return either a valid `LogEntry` or a parsing error.

This allowed the program to handle expected failures without stopping unexpectedly or using a special value to represent an error. 

For example, the file reading function returns:

```rust
fn read_file(filename: &str) -> Result<String, std::io::Error>
```

The worker handles the result returned by the file reading operation:

```rust
let contents = read_file(&filename)?;
```

The program also handles the worker result in `main()` and reports an error when a file cannot be read.

---

## 10. Testing

### Tests performed

| Test | Command or input | Result |
|---|---|---|
| Normal input | `cargo run -- input/mixed.log` | 3 valid entries; one of each category |
| Empty input | `cargo run -- input/empty.log` | Zero entries and zero malformed lines |
| Malformed input | `cargo run -- input/malformed.log` | 2 valid entries and 2 malformed entries |
| Missing file | `cargo run -- input/missing.log` | Worker reports a file-reading error |
| Multiple files | `cargo run -- input/mixed.log input/malformed.log input/empty.log` | One summary produced for each file |
| Unit tests | `cargo test` | 10 tests passed |

---

## 11. Limitations and Possible Improvements

The current program does not:

- validate timestamp syntax;
- report the line numbers of malformed entries in the final summary;
- combine all file summaries into one grand total;
- limit the number of worker threads;
- benchmark sequential and parallel performance.

Possible future improvements include:

- validating timestamps;
- storing malformed line numbers and error categories;
- adding a combined summary;
- using a bounded thread pool;
- adding a performance benchmark;
- improving report formatting.