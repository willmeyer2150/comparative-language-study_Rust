# Language Strength Program: Parallel Log-File Analyzer

## 1. Experiment Objective

[What are you building? What question or requirement will it address?]

Rust is a good fit for log analysis because ownership and borrowing make data flow explicit. `Result` makes failure handling explicit in the program. Finally, Rust's type system supports concurrent processing and prevents ordinary data races in safe Rust, although it does not automatically prevent every concurrency problem.

Log files are text files where a program records events as it runs. For example, a server starting, a request taking too long or a connection failing. They can become very long, so manually reading them to find patterns is tedious.

This analyzer will take one or more log file paths, read the files, and turn their contents into a summary. The proposed format of this program will represent each nonempty line as one event:

`2026-12-06T10:17:11Z|ERROR|connection failed`

The line contains a timestamp, a category, and a message. The analyzer could count how many entries are `INFO`, `WARN`, and `ERROR`, identify malformed lines, and report those totals for each file and across files.

The user gets a quick overview that can help answer questions like:

- Did this run have errors? 
- Which file had the most?
- Were there malformed entries?

The analyzer reports those findings. It doesn't repair the underlying problem.

For this experiment, a consistent log format will be defined so parsing is manageable. Real software logs often use different formats, so supporting all log files would be a much larger project.

Questions that will be answered from this experiment:

1. Why parsing initially borrows from the input `String`.
2. When parsed records must take ownership.
3. Why worker threads can safely return summaries.
4. How Rust prevents shared mutable state problems.
5. How the same design might differ in C++ or Python.

Pathway:

1. Fill the notebook’s objective and requirements.
2. Define the command-line and log-format contract.
3. Add command-line validation.
4. Add file reading with Result.
5. Parse individual lines into a borrowed LogEntry.
6. Add owned records and sequential statistics.
7. Add unit tests for valid and invalid log lines.
8. Add parallel processing across multiple files.
9. Document ownership, borrowing, Result, iterators, closures, and safe concurrency.
10. Compare the design with a possible Python or C++ implementation.

## 2. Program Requirements

The program must:

- accept one or more log-file paths from the command line;
- reject an invocation with no input files;
- read each supplied file;
- report file-reading errors with the affected filename;
- parse each nonempty line as a structured log entry;
- classify entries as `INFO`, `WARN`, or `ERROR`;
- report malformed lines or count them in the summary;
- compute useful summaries for each file;
- process separate files concurrently;
- produce clearly labeled output.


### Empty Input

- No filenames supplied on the command line: command-line error.
- An empty file supplied as a filename: valid input with zero entries.

## 3. Input and Output Contract

### Input

The program receives one or more filenames as command-line arguments.

Command format:

language-strength <log-file> [<log-file> ...]

Example:

cargo run -- input/server-a.log input/server-b.log

### Input Validation and Errors

The program rejects an invocation with no filenames and prints a usage message.

If a file cannot be read, the program reports the filename and the operating-system error, then exits with a nonzero status.

File-reading errors stop processing because the file cannot be read. Parsing
errors are reported with the filename and line number, but processing
continues with later lines.

### Processing Rules

Each nonempty log line is split using the `|` character. A valid line must contain exactly three fields:

1. timestamp
2. category
3. message

The timestamp and message must not be empty or whitespace-only. The category must be one of `INFO`, `WARN`, or `ERROR`.

The parser returns a borrowed `LogEntry` when parsing succeeds. The fields borrow their text from the original input line rather than allocating new strings.

The parser returns a `ParseError` when the line has the wrong number of fields, contains an empty or whitespace-only field, or contains an unsupported category.

### Output

Stage 1 reports each accepted filename.

Stage 2 reports the number of bytes read from each file.

Later stages report parsed-entry counts, category counts, malformed lines, and combined results.

## 4. Implementation Plan

### Stage 1: Command-Line Validation

- Accept and validate one or more log-file paths with command-line validation using a minimal input contract.

It should:

1. collect command-line arguments
2. reject zero input files - usage error
3. accept one or more file paths
4. print a usage message for invalid invocation
5. temporarily print the accepted paths.

### Stage 2: File Reading

- Read each supplied file with a function that returns Result<String, std::io::Error>. Report successful reads and file errors.

### Stage 3: Log-Line Parsing

- Parse one line at a time into a borrowed LogEntry value. 

The parser will:

- split the line into fields;
- require exactly three fields;
- reject empty and whitespace-only fields;
- convert the category text into an `EntryType` enum;
- return a `Result<LogEntry, ParseError>`;
- preserve the original input text through borrowed string slices.

### Stage 4: Sequential Analysis

- Store or process parsed records and calculate counts for total entries, INFO entries, WARN entries, ERROR entries, and malformed lines.

### Stage 5: Parallel File Analysis

- Process separate input files concurrently and combine the summaries without shared mutable state.

## 5. Implementation Checkpoints

### 5.1 Stage 1: Command-Line Validation

#### Goal

Accept one or more log-file paths from the command line. Reject an invocation with no paths and display a usage message. For valid input, temporarily print each accepted path.

#### Implementation

The program collects command-line arguments with `env::args().collect()`.

Because `arguments[0]` is the program name, the program checks whether
`arguments.len() < 2` to detect an invocation with no user-supplied files.

The filenames are accessed with `&arguments[1..]`, which represents one or more
user-supplied paths.

#### Evidence

No filenames:

```bash
cargo run
```

Output:

```text
Usage: language-strength <log-file> [<log-file> ...]
```

Exit status: `1`.

One filename: 

```bash
cargo run -- input/mixed.log
```

The program accepted the filename and processed the file successfully.

Multiple filenames:

```bash
cargo run -- input/mixed.log input/empty.log
```

The program accepted and processed both filenames successfully.

#### Problems or Revisions

The initial implementation required exactly two total command-line arguments,
which allowed only one user-supplied filename. The validation was changed to
`arguments.len() < 2`, and the program now processes the slice
`&arguments[1..]` so that one or more filenames are accepted.

### 5.2 Stage 2: File Reading

#### Goal

Read every supplied file using a separate `read_file` function that returns `Result<String, std::io::Error>`. Report the number of bytes read for successful files and report an error for unreadable files.

#### Implementation

The `read_file` function accepts one borrowed filename and returns `Result<String, std::io::Error>`. The `fs::read_to_string` function returns the file contents when reading succeeds or an I/O error when it fails.

The `main` function loops over `&arguments[1..]` so every user supplied filename is processed. The contents are borrowed by the `println!` call to report the number of bytes read. The program currently stops at the first file reading error.

#### Evidence

The program was checked and tested from the `programs/language-strength` directory.

Build check:

```bash
cargo check
```

Result:

```text
Finished `dev` profile
```

One existing file:

```bash
cargo run -- input/mixed.log
```

Output:

```text
Read 125 bytes from `input/mixed.log`.
```

Exit status: `0`.

Multiple existing files

```bash
cargo run -- input/mixed.log input/empty.log
```

Output:

```text
Read 125 bytes from 'input/mixed.log'.
Read 0 bytes from 'input/empty.log'.
```

Exit status: `0`.

Missing file: 

```bash
cargo run -- input/missing.log
```

Output:

```text
Could not read 'input/missing.log': No such file or directory (os error 2)
```

Exit status: `1`.

No input files:

```bash
cargo run
```

Output:

```text
Usage: language-strength <log-file> [<log-file> ...]
```

Exit status: `1`.

These tests show that the program can read one file, read multiple files, successfully read an empty file, reject a missing file, and reject an invocation with no filenames.

#### Problems or Revisions

The initial implementation selected only `arguments[1]`, which would process only the first user supplied file. It was revised to loop over `&arguments[1..]`.

The file reading function intially contained the loop, but the loop belongs in `main` because `read_file` is responsible for reading one file and returning one `Result`.

### 5.3 Stage 3: Log-Line Parsing

#### Goal

Parse each nonempty log line into a borrowed `LogEntry` value. Reject malformed
lines with explicit parsing errors while continuing to process the remaining
lines.

#### Implementation

The program defines:

- `EntryType`, with `Info`, `Warn`, and `Error` variants;
- `LogEntry<'a>`, which borrows the timestamp and message from the input line;
- `ParseError`, with `WrongFieldCount`, `EmptyField`, and `InvalidCategory`
  variants.

The `parse_line` function:

1. splits each line on `|`;
2. requires exactly three fields;
3. rejects empty and whitespace-only fields;
4. converts the category text into an `EntryType`;
5. returns either a borrowed `LogEntry` or a `ParseError`.

The main file-processing loop uses `contents.lines()` and reports the filename
and line number for malformed entries.

#### Evidence

`cargo check` completed successfully.

`cargo test` completed successfully with seven passing tests.

A valid mixed log file produced three parsed entries:

```text
Line 1: Info | 2026-12-06T10:15:22Z | server started
Line 2: Warn | 2026-12-06T10:16:04Z | slow response
Line 3: Error | 2026-12-06T10:17:11Z | connection failed
```

A malformed log file reported:

```text
Could not parse 'input/malformed.log' line 2: WrongFieldCount
Could not parse 'input/malformed.log' line 4: InvalidCategory
```

An empty log file produced no parsed entries.

#### Problems or Revisions

The parser initially checked only for empty strings. It was revised to use trim().is_empty() so that whitespace-only fields are rejected.

The parser also initially contained a misspelled `EmptyField` variant. The variant name and its uses were corrected.

### 5.4 Stage 4: Sequential Analysis

#### Goal

- Define a `FileSummary` struct containing the filename and summary counts.
- Process each file sequentially.
- Count valid entries by category.
- Count malformed entries.
- Return the completed summary to the caller.

#### Implementation

The `FileSummary` struct stores:

- the filename;
- the total number of valid entries;
- the number of INFO entries;
- the number of WARN entries;
- the number of ERROR entries;
- the number of malformed entries.

The `analyze_contents` function creates a summary with zeroed counters and processes the file sequentially using `contents.lines()`.

Blank lines are skipped. Each nonempty line is passed to `parse_line`.

When parsing succeeds, `total_entries` and the appropriate category counter are increased. When parsing fails, `malformed_count` is increased.

The function returns the completed `FileSummary` to `main`, which prints the summary.

If parsing fails, `malformed_count` is increased and processing continues.

#### Evidence

A mixed log file produced:

```text
File: input/mixed.log
Total entries: 3
INFO entries: 1
WARN entries: 1
ERROR entries: 1
Malformed entries: 0
```

A malformed log file produced:

```text
File: input/malformed.log
Total entries: 2
INFO entries: 1
WARN entries: 1
ERROR entries: 0
Malformed entries: 2
```

An empty log file produced:

```text
File: input/empty.log
Total entries: 0
INFO entries: 0
WARN entries: 0
ERROR entries: 0
Malformed entries: 0
```

`cargo check` completed successfully. The ten unit tests passed, including parser tests and summary-analysis tests.

#### Problems or Revisions

The initial summary construction omitted the required filename field. The
field was added and initialized with `filename.to_string()`.

The original line-processing loop in main was replaced with a call to
`analyze_contents` so that each file is analyzed only once.

### 5.5 Stage 5: Parallel File Analysis

#### Goal

- Create one worker thread for each input file.
- Move an owned filename into each worker.
- Read and analyze files independently.
- Return each worker's `FileSummary` or file-reading error.
- Join the workers and print their results.

#### Implementation

The program imports `std::thread` and creates a vector of worker handles.

For each input filename:

1. the filename is cloned into an owned `String`;
2. a worker thread is created with `thread::spawn`;
3. the `move` closure transfers ownership of the filename to the worker;
4. the worker reads the file;
5. the worker analyzes the contents with `analyze_contents`;
6. the worker returns `Result<FileSummary, std::io::Error>`.

The main thread stores the worker handles and later calls `join()` on each one.
It handles three outcomes:

- successful file analysis;
- a file-reading error;
- a worker-thread panic.

The workers do not share mutable counters. Each worker creates its own
`FileSummary` and returns it to the main thread.

#### Evidence

The program was checked with:

```bash
cargo fmt -- --check
cargo check
cargo test
```

All checks completed successfully. The test suite contained ten passing tests.

The threaded program was run with three files:

```bash
cargo run -- input/mixed.log input/malformed.log input/empty.log
```

The program produced one summary for each input file:

```text
File: input/mixed.log
Total entries: 3
INFO entries: 1
WARN entries: 1
ERROR entries: 1
Malformed entries: 0

File: input/malformed.log
Total entries: 2
INFO entries: 1
WARN entries: 1
ERROR entries: 0
Malformed entries: 2

File: input/empty.log
Total entries: 0
INFO entries: 0
WARN entries: 0
ERROR entries: 0
Malformed entries: 0
```

The program exited successfully with status `0`.

#### Problems or Revisions

The initial threaded implementation needed an explicit closure return type
because Rust could not infer the error type for the worker's `Result`.

The worker closure was annotated as:

```rust
Result<FileSummary, std::io::Error>
```

A loop syntax error was also corrected from `fn handle in handles` to
`for handle in handles`.

The program uses one worker per file rather than splitting a single file into
chunks. This avoids complications with splitting lines across chunk
boundaries while still demonstrating safe concurrent file processing.

## 6. Test Cases and Results

| Test Case | Expected Result | Actual Result | Status |
|---|---|---|---|
| No filenames | Usage message and nonzero exit | Usage message displayed; exit status 1 | Pass |
| One filename | One file accepted | `input/mixed.log` processed successfully | Pass |
| Multiple filenames | Every file is accepted | `input/mixed.log` and `input/empty.log` processed successfully | Pass |
| Existing file | File is read successfully | Read 125 bytes from `input/mixed.log` | Pass |
| Multiple existing files | Every file is read | Read 125 bytes and 0 bytes from the two files | Pass |
| Missing file | Filename and read error reported | Error reported for `input/missing.log`; exit status 1 | Pass |
| Empty file | Successful read of zero bytes | Read 0 bytes from `input/empty.log` | Pass |
| Filename containing spaces | File is handled when quoted | Not tested | Pending |
| Valid INFO line | Returns an Info LogEntry | Parser test passed | Pass |
| Valid WARN line | Returns a Warn LogEntry | Parsed by mixed.log | Pass |
| Valid ERROR line | Returns an Error LogEntry | Parsed by mixed.log | Pass |
| Too few fields | Returns WrongFieldCount | Parser test passed | Pass |
| Too many fields | Returns WrongFieldCount | Parser test passed | Pass |
| Empty field | Returns EmptyField | Parser test passed | Pass |
| Whitespace-only field | Returns EmptyField | Parser test passed | Pass |
| Invalid category | Returns InvalidCategory | Parser test passed and malformed.log reported it | Pass |
| Empty file Summary | Produces no parsed entries | `empty.log` processed successfully | Pass |
| Multiple files analyzed concurrently | Every file produces a summary | Three summaries produced for mixed, malformed, and empty files | Pass |
| Worker file-reading error | The affected worker reports an error | Not tested after concurrency implementation | Pending |

## 7. Concepts and Techniques Observed

- **Enums:** `EntryType` represents the supported log categories.
- **Structs:** `LogEntry` represents one parsed record and `FileSummary`
  represents aggregate results.
- **Borrowing:** `LogEntry<'a>` borrows text from the input line.
- **Lifetimes:** The lifetime ensures borrowed fields do not outlive the input.
- **Result:** File reading and parsing represent success or failure explicitly.
- **Pattern matching:** `match` converts categories and handles results.
- **Iterators:** `lines()` processes input lines and `any()` checks fields.
- **Unit testing:** Tests verify valid input and individual failure cases.
- **Threads:** Separate files are analyzed by independent workers.
- **Ownership transfer:** `move` transfers each filename into its worker.
- **Join handles:** `join()` waits for workers and retrieves their results.
- **Safe concurrency:** Workers use separate summaries instead of shared mutable
  counters.
- **Nested results:** Worker results distinguish file errors from thread
  panics.

## 8. Design and Comparison Notes

### Data and Types

The program uses an enum for the fixed set of log categories and a struct for
each parsed entry. The entry borrows its timestamp and message rather than
allocating new strings during parsing.

### Organization

The program separates file reading, line parsing, sequential analysis, and
parallel coordination. The worker performs the file-specific work, while the
main thread coordinates workers and displays their results.

### Input and Error Handling

File-reading errors and parsing errors are represented separately. File
errors stop processing because the file could not be read. Parsing errors are
reported with the filename and line number while processing continues.

### Output

### Output

For each input file, the program displays:

- the filename;
- the total number of valid entries;
- the number of INFO entries;
- the number of WARN entries;
- the number of ERROR entries;
- the number of malformed entries.

The program currently prints summaries in the order that worker handles are
joined. The files are processed by separate workers, but no performance claim
is made because a benchmark has not yet been completed.

### Tradeoffs

Borrowing avoids copying the timestamp and message during parsing, but the
borrowed records cannot outlive the input `String`. This is useful for
demonstrating Rust's ownership model. A later stage will decide whether
summaries need owned data.

Parallel processing may reduce total processing time for multiple independent
files, but it adds thread-management complexity. The program avoids shared
mutable state by giving each worker its own filename and summary. Threads do
not automatically solve every concurrency problem, and creating too many
threads could also reduce performance.

## 9. Final Evaluation

The program currently satisfies the main language-strength requirements.

Completed features include:

- command-line processing for one or more files;
- file reading with `Result`;
- structured log parsing;
- enums and structs;
- borrowed log-entry fields;
- whitespace validation;
- malformed-entry counting;
- sequential summary analysis;
- unit tests;
- one worker thread per input file;
- ownership transfer with `move`;
- worker joining with `JoinHandle`;
- safe separation of per-file summary state.

The program demonstrates why Rust is useful for this task: file ownership,
borrowed parsing, explicit error values, and safe concurrency are visible in
the program design.

Remaining optional improvements include:

- detailed storage of malformed line numbers;
- a combined summary across all files;
- performance benchmarking;
- a more polished report format;
- a separate integration-test layer.

### Example Output

Use the three file run output already recorded

### Edge-Case Output

Use the empty file or missing file output.

## 10. Sources

### [Source Title or Organization]

### The Rust Programming Language

https://doc.rust-lang.org/book/

- Used to study ownership, borrowing, error handling, and threads.

### Fearless Concurrency

https://doc.rust-lang.org/book/ch16-00-concurrency.html

- Used to understand thread spawning, ownership transfer, and safe concurrency.

### `std::thread::spawn`

https://doc.rust-lang.org/std/thread/fn.spawn.html

- Used to verify the worker-thread API.

### `std::fs::read_to_string`

https://doc.rust-lang.org/std/fs/fn.read_to_string.html

- Used to understand file reading and I/O errors.

### `std::thread::JoinHandle`

https://doc.rust-lang.org/std/thread/struct.JoinHandle.html

- Used to understand how the main thread waits for worker results.