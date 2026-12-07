# Common Comparison: Rust Word-Frequency Analyzer

## 1. Program Overview

### Purpose

This Common Comparison Program is a Rust text processing application that reads one UTF-8 text file, converts its contents into normalized words, counts how often each word appears, calculates summary statistics, and prints a report. It was developed as a common program for comparing language features across different implementations. It adapts the word analysis portion of the CS315 Project 03 Phase 2, but instead of using that project’s binary search tree and priority queue, it uses Rust’s standard `HashMap` collection.

The program demonstrates file input, command-line validation, strings, collections, functions, error handling, word statistics, unit testing, and formatted output. Its current report includes the filename, total words, unique words, average word length, longest word, and most frequent word with its count. Sorted frequency rows and a list of the top occuring words are not implemented.

### Program category

- Common language comparison program exeriment and build

### Source code

- Main source: [`src/main.rs`](src/main.rs)
- Project manifest: [`Cargo.toml`](Cargo.toml)
- Supporting source: None
- Input files: [`input/`](input/)

### Development notebook

- Notebook: [`notebook.md`](../../experiment_documentation/common-comparison-program/notebook.md)
- Related experiment notes: None

### Current status

- [X] Builds successfully
- [X] Runs successfully
- [X] Unit tests pass
- [X] Sample input/output recorded
- [X] Documentation complete

---

## 2. What the Program Does

This Rust program reads exactly one UTF-8 text file supplied by the user and analyzes its words. It validates the command-line arguments, reports errors when the file cannot be read, tokenizes the text, converts alphabetic characters to lowercase, treats punctuation and whitespace as separators, and preserves apostrophes only when they occur between alphabetic characters. It then counts word frequencies with a `HashMap<String, usize>` and calculates summary statistics.

The program at a glance:

1. Validates that exactly one input file path was supplied.
2. Reads the file contents into a `String`.
3. Tokenizes and normalizes the text into a `Vec<String>`.
4. Counts repeated words in a `HashMap<String, uszie>`.
5. Calculates total words, unique words, average word length, longest word and most frequent word.
6. Prints a formatted report containing the filename and results.

### Problem or question solved

This program solves the text-processing problem of summarizing word usage in a text file. It also provides a basis for comparing how Rust handles strings, collections, borrowing, ownership, explicit error handling, optional values, and unit testing compared with Python.

For example:

- How does Rust process and normalize text?
- How does Rust use ownership and borrowing when processing collections?
- How does Rust make file-reading errors explicit?
- How can Rust represent statistics that may not exist for empty input?

---

## 3. Building and Running the Program

### Requirements

- Rust toolchain
- `Cargo`
- No external dependencies

### Build

Run these commands from:

```text
programs/common-comparison
```

For a standard build:

```bash
cargo build
```

For an optimized build:

```bash
cargo build --release
```

### Run

The program accepts exactly one input file path:

```bash
cargo run -- input/sample.txt
```

The `--` separates Cargo's options from the program's command-line argument.

### Run tests

```bash
cargo test
```

The test suite covers tokenization, capitalization, punctuation, apostrophes, word counting, average word length, longest word selection, and highest frequency word selection.

### Optional validation

```bash
cargo check
cargo clippy
cargo fmt --check
```

---

## 4. Input and Output

### Input format

The program accepts exactly one command-line argument: the path to a UTF-8 text file.

Example command:

```bash
cargo run -- input/sample.txt
```

The input file may contain ordinary text, punctuation, whitespace, capitalization, and apostrophes.

Example input file, [sample.txt](input/sample.txt):

```text
Rust is fast. Rust is safe!

Hello, HELLO! Rust... rust?
```

The tokenizer:
- Converts alphabetic characters to lowercase.
- Treats punctuation and whitespace as word separators.
- Ignores empty tokens.
- Preserves apostrophes only when they occur between alphabetic characters.
- Accepts alphabetic Unicode characters.

### Input validation
The program handles input as follows:

| Status | Result |
|---|---|
| If no filename is supplied | Prints a usage message and exits with status 1 |
| If more than one filename is supplied | Prints a usage message and exits with status 1 |
| If the file does not exist or cannot be read | Prints an error containing the filename and exits with status 1 |
| An empty file is valid input |  Produces zero words, zero unique words, an average length of 0.00, and none for optional word statistics |
| A file containing only punctuation is valid input | Produces the same zero word result.
| Leading and trailing apostrophes | Treated as separators |

- An apostrophe is preserved when it occurs between alphabetic characters, as in can't.
- Malformed records do not apply because the program processes unstructured text rather than structured records.

### Sample output

For [sample.txt](input/sample.txt):

```text
Read 56 characters from 'input/sample.txt'.
Text Analysis Report
File: input/sample.txt

Total words: 10
Unique words: 5
Average word length: 3.80
Longest word: hello
Most frequent word: rust (4)
```

### Output explanation

- Read 56 characters reports the number of Unicode characters read from the file.
- Total words reports the number of normalized tokens.
- Unique words reports the number of distinct words.
- Average word length reports the average number of Unicode characters per word, formatted to two decimal places.
- Longest word reports the longest normalized word.
- Most frequent word reports the word with the highest count and its frequency.
- Empty input displays none when no longest or most frequent word exists.

---

## 5. Rust Language Features Demonstrated

| Rust feature | Where it appears | What it demonstrates |
| ------------ | ---------------- | -------------------- |
| Ownership and borrowing | `read_file`, `tokenize`, `count_words`, and the statistics functions | Rust distinguishes owned values such as `String` from borrowed `&str` and `&[String]` data. |
| `Result<T, E>` and `match` | `read_file` and `main` | File-reading errors are represented explicitly and handled through pattern matching. |
| `Vec<String>` | `main` and `tokenize` | Stores command-line arguments and normalized words. |
| `HashMap<String, usize>` | `count_words` and `highest_frequency` | Stores word counts and supports frequency analysis. |
| `Option<T>` | `longest_word`, `highest_frequency`, and `Statistics` | Represents statistics that may not exist for empty input. |
| Unit testing with `#[cfg(test)]` | Test module in `main.rs` | Separates test code from normal program execution and verifies behavior. |

### Feature explanation: Ownership and borrowing

The program uses owned `String` values for file contents and words, while functions borrow data with `&str` and `&[String]` when they only need to inspect it. This shows how Rust makes ownership and borrowing visible in function signatures.

---

## 6. Important Design Decisions

### Decision 1: Read the entire file with `read_to_string`

The program uses `std::fs::read_to_string` to load the complete input file into an owned `String` before processing it.

### Alternatives considered

- Read the file line by line with a buffered reader.
- Stream the file incrementally instead of storing the entire contents.

The program is intended to analyze small text files, so reading the entire file keeps the implementation simple and makes the tokenizer easy to apply to the complete text. It also provides a clear example of Rust's `Result<String, std::io::Error>` error-handling model.

### Effect on the program

- The file contents are owned by the program while they are analyzed.
- The tokenizer can process the complete text as one `&str`, but very large files would use more memory than a streaming approach.

### Decision 2: Preserve only internal apostrophes

The tokenizer preserves an apostrophe only when it occurs between alphabetic characters, as in `can't`. Leading, trailing, and other apostrophes are treated as separators.

### Alternatives considered

- Treat every apostrophe as punctuation.
- Preserve every apostrophe as part of a word.
- Use a simple `split`, `filter`, and `map` pipeline without lookahead.

Treating internal apostrophes as part of a word produces more intuitive results for the end user. The original iterator pipeline could handle ordinary punctuation but could not determine whether an apostrophe was internal. The final implementation uses a `peekable` character iterator to inspect the next character.

### Effect on the program

- Words such as `can't` remain single tokens.
- Leading and trailing apostrophes do not become part of a word.
- While the tokenizer is more explicit, it is slightly more complex than a simple split based solution.

---

## 7. Comparison with Python

Both Python and Rust can easily create programs to read a text file, normalize words, count frequencies, and calculate summary statistics. The strong contrast points relate to how Rust handles ownership and collections. 

Additionally, error handling and file read errors is another area where Rust and Python differ. While Python uses exceptions with `try`/`except`, Rust requires explicit handling of file read errors through `Result`.

### Top Comparisons

| Topic | Rust implementation | Python comparison |
| ------- | ------------------- | ----------------- |
| File input and errors | `fs::read_to_string` returns `Result<String, std::io::Error>`. The caller uses `match` to handle success or failure explicitly. | `open(...).read()` returns the file contents or raises an exception. The caller can use `try`/`except`, but Python does not require error handling in the function's return type. |
| Text storage and collections | Rust uses owned `String` values, borrowed `&str` and `&[String]` references, `Vec<String>` for words, and `HashMap<String, usize>` for frequencies. | Python uses `str`, `list`, and `dict`. Memory management is automatic, and functions do not need separate borrowed reference types in their signatures. |

### Main comparison summary

Rust makes ownership, borrowing, and file-read failure visible in the program's types. Python provides a shorter implementation because its strings and collections are managed automatically and its error handling using exceptions does not appear in the normal return type.As a consequence, Rust requires more explicit code, but the compiler helps verify ownership and error-handling paths before the program runs. Python is more concisely readable and flexible, but more responsibility for runtime errors and object management is handled by the programmer.

---

## 8. Difficulty Encountered

### Challenge

The initial tokenizer I built used a simple `split`, `filter`, and `map` pipeline. This worked for ordinary words and punctuation, but it could not determine whether an apostrophe belonged inside a word. For example, a contraction such as `can't` needed to remain one word, while a leading or trailing apostrophe needed to act as a separator.

For example, the initial approach could not distinguish between these cases:

```text
can't       -> should remain one word
'hello      -> apostrophe should be ignored
hello'      -> apostrophe should be ignored
```

### Resolution

I replaced the simple splitting pipeline with an explicit character scanner. The scanner uses a `peekable` iterator to inspect the next character and preserves an apostrophe only when the current word is nonempty and the next character is alphabetic.

```rust
let mut characters = text.chars().peekable();

while let Some(character) = characters.next() {
    // ...
    let next_is_alphabetic = match characters.peek() {
        Some(next_character) => next_character.is_alphabetic(),
        None => false,
    };
}
```

### What I learned

I learned that Rust provides a concise iterator pipeline that works well when separators can be identified independently. In the context of more challenging edge cases, a lookahead is key. Rust's iterator and `Option` API supports building a scanner that makes it possible to make the next character check explicit without consuming the character.

---

## 9. Useful Rust Feature

### Feature

Borrowing with references and slices

### Why it was useful

Borrowing allows functions to inspect the same word list without taking ownership of it. This lets the program use the tokenized words for counting and then reuse them for calculating statistics.


Functions such as these borrow their input:

```rust
fn count_words(words: &[String]) -> HashMap<String, usize>
fn average_word_length(words: &[String]) -> f64
fn longest_word(words: &[String]) -> Option<&String>
```

In `main`, the same `words` value is passed to multiple functions:

```rust
let frequencies = count_words(&words);
let average = average_word_length(&words);
let longest = longest_word(&words);
```