# Common Comparison Program: Word-Frequency Analyzer

## 1. Experiment Objective

This program implements a common text-processing program in Rust for comparison with implementations in other languages. The intended final program will read a text file, break it into normalized words, count word frequencies, compute statistics, and display a formatted summary report.

This Rust program will compare file input and invalid input handling, strings, collections, functions, statistics, and output formatting. It is based on the CS315 Project 03 Phase 2, but is simplified by using a standard frequency table rather than the binary search tree or priority queue. 

This program adapts the tokenization of words and the frequency analysis from
CS315 Project 03 Phase 2. The original project used a scanner, binary search
tree, and priority queue; this comparison version implements the requirements of text processing while using Rust's standard collections.

Current implementation status: 

Completed:
- file reading
- command-line validation
- tokenization
- apostrophe handling
- word counting
- average word length
- longest word
- highest-frequency word
- unit tests for counting and highest frequency
- fix final statistics integration in main
- unit tests for count_words
- unit tests for highest_frequency
- constructing and using Statistics
- deterministic report formatting

Optional polish (incomplete):

- sorted frequency rows or top-frequency-word list
- final integration tests for missing and invalid command-line input
- final integration tests for missing files
- optional edge-case tests for empty frequency maps and frequency ties

## 2. Common Program Requirements

The program must do:

- read a text file supplied by the user
- handle missing or invalid filenames
- tokenize the input into words
- store and process word frequencies
- compute useful statistics
- organize the implementation into functions
- produce clearly formatted output

## 3. Input and Output Contract

### Command format

The program accepts exactly one command-line argument:

```text
common-comparison <input-file>
```

Example:

```bash
cargo run -- input/sample.txt
```

The first value returned by `std::env::args()` is traditionally the program name, so the input filename is the second element of the collected argument vector.

### Invalid command-line input

- If no file name is found, print a usage message and exit with a nonzero status.
- If more than one filename provided, print a usage message and exit with a nonzero status.

### File errors

- If the file name cannot be opened or read, the program prints an error containing the filename and exits with a nonzero status.

### Word Normalization

The tokenizer:

- Convert alphabetic characters to lowercase
- Treats punctuation and whitespace as separators
- Ignore empty tokens
- Preserves apostrophes only when they occur between alphabetic characters

It uses a `peekable` character iterator to inspect the character following an apostrophe. Alphabetic Unicode characters are accepted rather than limiting input to ASCII letters.

### Empty Input

- Empty files are valid inputs.
- The program should report zero words and zero unique words without dividing by zero.

### Output

The summary statistics report will include the following:

- The input filename
- The total wordcount
- The unique word count
- The average word length
- Most frequent words.

## 4. Rust Implementation Plan

The implementation will be built in small, testable stages. The goal is for each stage to produce a working program before the next functionality is added.

### Stage 1: Command-line interface

- `std::env::args()` collects the command line arguments.
- The program will require exactly one input filename provided by the user.
- The first argument will be the executable and the valid input will contain two total arguments.

### Stage 2: File Reading

- Implement a function to read the entire file and return either its contents or an I/O error. `main` will decide how to display the error and terminate.
- The filename is borrowed, while the returned file contents are an owned `String`.
- Rust requires the program to address both successful and failed reads. A `match` statement makes the branches explicit.

### Stage 3: Tokenization

- Implement a tokenizer that converts the file contents into normalized words.
- The transformation pipeline:

```rust
text.split(...)
    .filter(...)
    .map(...)
    .collect()
```

Each closure performs one small operation:

- `split` identifies separators
- `filter` removes empty pieces
- `map` normalizes each word
- `collect` builds the final `Vec<String>

Rules planned for the program:

1. alphabetic characters are converted to lowercase
2. whitespace and punctuation separate words
3. apostrophes inside words will eventually be preserved
4. empty tokens are ignored.

The tokenizer will return: `Vec<String>`.

The initial `split`, `filter`, and `map` pipeline was sufficient for ordinary words and punctuation, but it could not determine whether an apostrophe was inside a word. The tokenizer needed to be revised to scan characters explicitly using the `peekable()` iterator.

The scanner maintains a current word and examines the next character when it sees apostrophe. An apostrophe is preserved only when the current word is nonempty and the next character is alphabetic.

### Stage 4: Frequency counting

- Words counts will be stored in: `HashMap<String, usize>`
- For every token, word counts will be incremented using the `HashMap` entry API.
- `count_words()` demonstrates borrowing and ownership

```rust
fn count_words(words: &[String]) -> HashMap<String, usize>
```

This function borrows the word list instead of taking ownership. It utilizes `clone()` on each word only when the word much become an owned key in the `HashMap`.

The `HashMap::entry` expresses the counting operation directly.

```rust
let count = frequencies.entry(word.clone()).or_insert(0);
*count += 1;
```

This says that if a word is new, insert `0`; then increment the resulting mutable count.

### Stage 5: Statistics

- The program computes the following:

1. total word count
2. unique word count
3. average word length
4. longest word
5. highest frequency word and its count

- Every input must produce zero counts, an average lenght of `0.00`, and `none` for statistics that do not have a meaningful result. 

### Stage 6: Sorting

The frequency table will be converted into a vector of word-count pairs and sorted by:

1. frequency descending
2. word alphabetically for ties

This produces deterministic output even though `HashMap` iteration order is not intended to be the report order.

### Stage 7: Report formatting

The program will print a clearly labeled report containing the filename, summary statistics, and top frequency words.

This plan uses a `HashMap` because the standard library provides an `Entry` API designed for insert in in place and then update the values. [Rust `HashMap` documentation](https://doc.rust-lang.org/std/collections/struct.HashMap.html)  

For deterministic output, the map entries should be copied into a `Vec` and sorted with a slice sorting method such as `sort_by`. [Rust slice sorting documentation](https://doc.rust-lang.org/std/primitive.slice.html)

The program constructs a `Statistics` value and passes it by reference to `print_report`. The report function is responsbile for presentation, while `main` coordinates reading, processing, and report generation.

The report currently displays the filename, total words, unique words, average word length, longest word, and most frequent word with its count.


## 5. Implementation Checkpoints

### 5.1 Command-line input

#### Goal: 

Accept exactly one input filename.

#### Implementation:

The program collects command-line arguments with `std::env::args()` and checks that the vector contains exactly two elements, including the program name.

#### Observed Rust features:

- `Vec<String>`
- iterator collection with `.collect()`
- borrowing with `&arguments[1]`
- conditional validation

#### Evidence:

Command tested:

```bash
cargo run -- input/sample.txt
```

Observed result:

```text
Read 56 characters from 'input/sample.txt'.
```

#### Problems or revisions:

The intial usage message said <input-files> even though the program accepts one file. It was updated to `<input-file>`.

### 5.2 File reading

`read_file` returns `Result<String, std::io::Error>` and delegates to
`std::fs::read_to_string`. `main` handles `Ok` by continuing and handles `Err`
by printing an error and exiting with status 1.

Observed Rust features include a borrowed filename parameter (`&str`), owned
file contents (`String`), the explicit success/failure type `Result`, and
`match` for handling `Ok` and `Err`.

### 5.3 Tokenization

#### Implementation

The implementation uses a mutable character scanner rather than the chained iterator methods. It maintains the following:

- a vector of completed words
- the current word being constructed
- a `peekable` character iterator

The tokenizer takes the current word and adds lowercased alphabetic characters as they are processed. When an apostrophe is encountered, the scanner uses lookahead to determine whether the next character is alphabetic. Separators finish the current word and add it to the result vector. 

- `tokenize` returns `Vec<String>`. 

#### Observed Rust Features

- `chars()` creates an iterator over characters.
- `peekable()` allows the next character to be inspected without consuming it.
- `while let Some(...)` processes characters until the iterator is exhausted.
- `String::push` adds one character.
- `String::extend` adds the lowercase character sequence.
- `std::mem::take` moves a completed word into the result vector and leaves an empty `String` behind.
- `Option` represents whether a next character exists.

#### Testing

The tokenizer tests cover standard and edge cases:

- ordinary words
- capitalization
- punctuation only input
- internal apostrophes
- leading apostrophes
- trailing apostrophes
- apostrophes not located between letters.

All tokenizer tests now pass.

#### Design observation

The original pipeline for tokenizing ordinary words was a concise iterator based solution using context free separators. The rules for the internal apostrophe required handling the context surrounding each character, so an explicit scanner and lookahead was clearer and easy to implement.

### 5.4 Frequency counting

`count_words` accepts a borrowed slice, `&[String]`, and returns a
`HashMap<String, usize>`. It uses the map's `entry` API to insert a zero count
when a word is first seen and increment the count for every occurrence.

The sample input produced five unique words from ten total words.

The counting implementation and its unit test are complete. The
`highest_frequency` test also confirms that the function receives the frequency
map and returns the expected word/count pair.

### 5.5 Statistics

The program now computes and reports total words, unique words, average word length, longest word, and highest frequency word.

#### Average word length

`average_word_length` accepts a borrowed slice of words and returns an `f64`. It counts Unicode characters with `chars().count()`, sums the lengths, and divides by the total number of words. Empty input returns `0.0` to avoid division by zero.

#### Longest word

`longest_word` returns `Option<&String>`. It returns `None` for an empty word list and otherwise retains a reference to the longest word found during one pass through the vector.

#### Highest frequency word

`highest_frequency` accepts a borrowed `HashMap<String, usize>` and returns `Option<(&String, usize)>`. It compares each word's count with the highest count found so far. If counts are tied, the alphabetically earlier word is selected.

#### Rust features observed

- `f64` for fractional averages
- `usize` for collection lengths and character counts
- `Option` for statistics that may not exist
- borrowed slices and map references
- tuple types for returning a word and its count
- explicit conversion from `usize` to `f64`

### 5.6 Formatted output

`print_report` receives `&Statistics` and formatst the completed analysis. It uses `match` to display either an optional word or `none` for empty input.

Sorted frequency rows have not yet been added.

## 6. Test Cases and Results

| Test case | Expected behavior | Actual result | Status |
|---|---|---|---|
| `input/sample.txt` | Read and process file | 56 characters, 10 words, 5 unique words | Pass |
| `input/empty.txt` | Zero-word result | 0 characters, 0 words, 0 unique words | Pass |
| `input/punctuation_only.txt` | Zero-word result | 0 characters, 0 words, 0 unique words | Pass |
| `tokenizes_and_lowercases_words` | Normalize capitalization | Unit test passed | Pass |
| `ignores_punctuation_only_input` | Return no tokens | Unit test passed | Pass |
| No filename | Usage message and nonzero exit | Not recorded yet | Pending |
| Two filenames | Usage message and nonzero exit | Not recorded yet | Pending |
| Missing file | Read error and nonzero exit | Not recorded yet | Pending |
| `counts_repeated_words` | Count each word accurately | Unit test passed | Pass |
| `finds_highest_frequency_word` | Return word and count | Unit test passed | Pass |
| Empty frequency map | Return `None` | Not tested yet | Pending |
| Equal-frequency words | Select alphabetically earlier word | Not tested yet | Pending |
| Sample integration run | Print all current statistics | 10 words, 5 unique, average 3.8, longest `hello`, most frequent `rust` with count 4 | Pass |
| Empty-file integration run | Zero counts and no optional words | 0 words, 0 unique words, average 0.00, longest none, most frequent none | Pass |

## 7. Rust Features Observed

- `Vec<String>` stores command-line arguments and tokenized words.
- `&str` and `&[String]` allow functions to borrow input without taking ownership.
- `String` owns dynamically sized text data.
- `Result<T, E>` makes file-reading failure explicit in the function type.
- `match` handles the two `Result` variants.
- Iterator methods and closures express the tokenization pipeline.
- `HashMap<String, usize>` stores mutable word counts.
- `#[cfg(test)]` compiles the unit-test module for test builds.

## 8. Comparison Notes

### Types

The program distinguishes borrowed text (`&str`), owned text (`String`), a
vector of owned words (`Vec<String>`), and a map from owned words to counts
(`HashMap<String, usize>`).

### Collections

The program uses `Vec<String>` for ordered words and
`HashMap<String, usize>` for frequencies. The map is appropriate for counting,
but its iteration order is not the desired report order; a later stage must
copy entries into a vector and sort them.

### Functions

The current functions separate file reading, tokenization, counting, and
coordination. This makes each transformation independently testable and keeps
`main` responsible for program flow rather than all processing details.

### File input

The program reads the entire UTF-8 file into a `String` with
`std::fs::read_to_string`. This is simple and suitable for the current project,
but it loads the whole file into memory rather than processing it line by line.

### Error handling

Rust represents file-reading failure through `Result<String, std::io::Error>`. The caller must explicitly choose how to handle `Ok` and `Err`. This makes the failure path visible in the program structure, but requires more code than a simple unchecked file-read operation.

### Output formatting

Current output is provisional and reports character count, total word count,
and unique word count. The final report will add statistics and sorted
frequency rows.

### Tradeoffs

## 9. Final Evaluation

Evaluation is not complete. The implementation currently satisfies the file
input, basic invalid-file handling, tokenization, collection, function, and
basic output portions of the brief. Sorting, statistics, final formatting, and
internal-apostrophe handling remain outstanding.

| Command | Expected behavior | Result | Exit status |
|---|---|---|---:|
| `cargo run --quiet` | Usage error | Usage message displayed | 1 |
| `cargo run --quiet -- file1.txt file2.txt` | Usage error | Usage message displayed | 1 |
| `cargo run --quiet -- missing.txt` | File-read error | Missing-file error displayed | 1 |
| `cargo run --quiet -- input/sample.txt` | Complete report | 10 words, 5 unique words, average 3.80 | 0 |
| `cargo run --quiet -- input/empty.txt` | Zero-value report | 0 words, 0 unique words, no optional results | 0 |

### Sample file output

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

### Empty file output

```text
Read 0 characters from 'input/empty.txt'.
Text Analysis Report
File: input/empty.txt

Total words: 0
Unique words: 0
Average word length: 0.00
Longest word: none
Most frequent word: none
```

## 10. Sources

### Rust Book: command-line arguments and `std::env::args`
 - https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html
  - Used to understand argument collection with `Vec<String>` and `.collect()`.

### Rust Standard Library

- `std::env::args`
  - https://doc.rust-lang.org/std/env/fn.args.html
  - Used for command-line input.

- `std::fs::read_to_string`
  - https://doc.rust-lang.org/std/fs/fn.read_to_string.html
  - Used to read the input file and handle file errors.

- `std::collections::HashMap`
  - https://doc.rust-lang.org/std/collections/struct.HashMap.html
  - Used to store and update word frequencies.

- Slice sorting
  - https://doc.rust-lang.org/std/primitive.slice.html
  - Used to create deterministic frequency output.
