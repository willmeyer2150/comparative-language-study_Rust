https://doc.rust-lang.org/book/ch01-01-installation.html
https://doc.rust-lang.org/book/ch01-02-hello-world.html
https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html
https://www.youtube.com/watch?v=0y6RKiIk6cs&t=494s

For floating-point comparison to C++
https://www.learncpp.com/

For bool comparison to C++
https://stackoverflow.com/questions/70097724/is-there-a-rust-equivalent-to-cs-operator-bool-to-convert-a-struct-into-a-b

Record the following:

Rust ownership, borrowing, and lifetimes
Rust traits and dynamic dispatch
Cargo, modules, and testing
Rust threads, channels, and data-race prevention
Rust Option and Result
C++ ownership/reference behavior
Python object references and exception handling
C++ or Python equivalents for the common comparison program

# Sources

## Citation convention

Use short author/title citations in the report:

- Official Rust documentation: `[Rust Book, Ch. 4]`
- Web article: `[Smith, 2025]`
- Video: `[Jones, 2024, 08:14]`

---

## Source records

### S01 — Rust ownership and borrowing

**Short citation:** `[Rust Book, Ch. 4]`

**Full citation:**  
The Rust Project. “Understanding Ownership.” *The Rust Programming Language*.  
https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html

**Source type:** Official documentation

**Topic(s):**

- Ownership and moves
- Borrowing and references
- Lifetimes
- Memory management

**What this source establishes:**

- Rust assigns each value an owner.
- Ownership can move between variables and functions.
- References allow borrowing without transferring ownership.
- Lifetimes describe how long references remain valid.

**How I used it:**  
Paraphrased the explanation of ownership and borrowing in the report and used it to interpret the ownership and borrowing experiments.

**Related experiment or program:**

- `experiment_documentation/feature-examples/ownership.md`
- `experiment_documentation/feature-examples/borrowing.md`

**Report location:**  
`report.md`, Section 5: Rust’s Distinctive Design

**Accessed:** 2026-12-05

---

### S02 — [Short descriptive title]

**Short citation:** `[Author or organization, year]`

**Full citation:**  
[Author or organization]. “[Page or article title].” *[Website or publication]*.  
[URL]

**Source type:** Official documentation / textbook / article / video / discussion

**Topic(s):**

- [Topic]
- [Topic]

**What this source establishes:**

- [Claim supported by the source]
- [Claim supported by the source]

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** YYYY-MM-DD

---

## Claim-to-source map

| Claim or topic | Source ID | Evidence in project | Report location |
|---|---|---|---|
| Rust ownership transfers when a non-`Copy` value is passed by value | S01 | `ownership.rs` and ownership experiment | Section 5 |
| Borrowing permits access without transferring ownership | S01 | `borrowing.rs` | Section 5 |
| Traits provide shared behavior across types | S03 | `generic_or_polymorphic_code.rs` | Section 5 |
| Cargo builds packages and runs tests | S04 | Cargo project and test commands | Section 3 |
| Rust concurrency uses ownership and synchronization primitives | S05 | Concurrency example | Sections 5 and 7 |
| Rust differs from C++ or Python in [specific way] | S06 | Comparison program or experiment | Section 7 |

---

## Sources not yet used

- [Source that may be useful later]
- [Source that needs a report section]


==============



# Samples below this

Below are eight starter entries. I’ve suggested documentation and likely claims; fill in the parts that depend on your own work, such as how you used each source, program paths, and report locations.

### **S02 — Rust Ownership, Borrowing, and Lifetimes**

**Short citation:** `The Rust Project Developers, n.d.`

**Full citation:**  
The Rust Project Developers. “What Is Ownership?”; “References and Borrowing”; “Validating References with Lifetimes.” *The Rust Programming Language*.  
https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html  
https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html  
https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html

**Source type:** Official documentation

**Topic(s):**

- Ownership and moves
- Borrowing and references
- Lifetimes and dangling references

**What this source establishes:**

- Rust tracks which variable owns a value and when that value is dropped.
- References let code use a value without taking ownership; lifetime rules help prevent references from outliving the values they refer to. [The Rust Programming Language](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html?utm_source=chatgpt.com)

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S03 — Rust Traits and Dynamic Dispatch**

**Short citation:** `The Rust Project Developers, n.d.`

**Full citation:**  
The Rust Project Developers. “Using Trait Objects to Abstract over Shared Behavior.” *The Rust Programming Language*.  
https://doc.rust-lang.org/book/ch18-02-trait-objects.html

**Source type:** Official documentation

**Topic(s):**

- Traits as shared behavior
- Trait objects and dynamic dispatch

**What this source establishes:**

- Trait objects let code work with different concrete types that implement the same trait.
- Calls through trait objects use dynamic dispatch, which offers flexibility with a runtime cost. [The Rust Programming Language](https://doc.rust-lang.org/book/ch18-02-trait-objects.html?utm_source=chatgpt.com)

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S04 — Cargo, Modules, and Testing**

**Short citation:** `The Rust Project Developers, n.d.`

**Full citation:**  
The Rust Project Developers. “Package Layout”; “Tests.” *The Cargo Book*.  
https://doc.rust-lang.org/cargo/guide/project-layout.html  
https://doc.rust-lang.org/cargo/guide/tests.html

**Source type:** Official documentation

**Topic(s):**

- Cargo project organization
- Rust modules and source files
- Unit, integration, and documentation tests

**What this source establishes:**

- Cargo uses conventions for organizing package files and targets.
- `cargo test` can run unit tests, integration tests, and documentation tests. [The Cargo Book](https://doc.rust-lang.org/cargo/guide/project-layout.html?highlight=Example\&utm_source=chatgpt.com)

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S05 — Rust Threads, Channels, and Data-Race Prevention**

**Short citation:** `The Rust Project Developers, n.d.`

**Full citation:**  
The Rust Project Developers. “Using Threads to Run Code Simultaneously”; “Transfer Data Between Threads with Message Passing”; “Extensible Concurrency with Send and Sync.” *The Rust Programming Language*.  
https://doc.rust-lang.org/book/ch16-01-threads.html  
https://doc.rust-lang.org/book/ch16-02-message-passing.html  
https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html

**Source type:** Official documentation

**Topic(s):**

- Spawning and joining threads
- Message passing with channels
- `Send` and `Sync` traits

**What this source establishes:**

- Rust’s standard library provides threads and channels for concurrent work and communication.
- Ownership and the `Send`/`Sync` rules restrict how values can be transferred or shared between threads, helping prevent unsafe data access. [The Rust Programming Language](https://doc.rust-lang.org/book/ch16-02-message-passing.html?utm_source=chatgpt.com)

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S06 — Rust `Option` and `Result`**

**Short citation:** `The Rust Project Developers, n.d.`

**Full citation:**  
The Rust Project Developers. “The `Option` Enum”; “Recoverable Errors with `Result`.” *The Rust Programming Language*.  
https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html  
https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html

**Source type:** Official documentation

**Topic(s):**

- Representing an optional value with `Option`
- Representing success or failure with `Result`
- Matching and propagating errors

**What this source establishes:**

- `Option<T>` represents a value that may be present (`Some`) or absent (`None`).
- `Result<T, E>` represents an operation that may succeed (`Ok`) or fail (`Err`), and Rust provides syntax for propagating errors. [Verify and tailor these claims to the specific examples you use.]

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S07 — C++ Ownership and Reference Behavior**

**Short citation:** `cppreference.com, n.d.`

**Full citation:**  
cppreference.com. “RAII”; “Reference Declaration.” *cppreference.com*.  
https://en.cppreference.com/w/cpp/language/raii  
https://en.cppreference.com/w/cpp/language/reference

**Source type:** Reference documentation

**Topic(s):**

- Resource management and object lifetime
- References as aliases
- Dangling references

**What this source establishes:**

- RAII ties the management of a resource to an object’s lifetime.
- A C++ reference aliases an existing object, and a reference can become dangling if that object’s lifetime ends first. [cppreference.com](https://en.cppreference.com/cpp/language/raii?utm_source=chatgpt.com)

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S08 — Python Object References and Exception Handling**

**Short citation:** `Python Software Foundation, n.d.`

**Full citation:**  
Python Software Foundation. “Errors and Exceptions.” *The Python Tutorial*.  
https://docs.python.org/3/tutorial/errors.html

[Add a Python documentation source about names, objects, and assignment if you discuss reference behavior.]

**Source type:** Official documentation

**Topic(s):**

- Python object references and assignment
- Exceptions and handling runtime errors

**What this source establishes:**

- [Add the source-supported explanation of how Python names refer to objects.]
- Python uses exceptions to signal errors, and `try`/`except` blocks can handle selected exceptions. [Python 3.15.2 documentation](https://docs.python.org/3/tutorial/errors.html?utm_source=chatgpt.com)

**How I used it:**  
[Explain whether you quoted, paraphrased, used an example, or used the source for background.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05

---

### **S09 — C++ or Python Equivalent for the Common Comparison Program**

**Short citation:** `[Author or organization, year]`

**Full citation:**  
[Author or organization]. “[Page or article title].” *[Website or publication]*.  
[URL]

**Possible starting sources:**  
For Python file input, see Python Software Foundation, “Input and Output”: https://docs.python.org/3/tutorial/inputoutput.html  
For C++ file input, see cppreference.com, “`std::basic_ifstream`”: https://en.cppreference.com/w/cpp/io/basic_ifstream

**Source type:** Official documentation / reference documentation

**Topic(s):**

- Reading text from a file
- Handling invalid input or file errors
- Processing records and producing summaries

**What this source establishes:**

- [Add the source-supported file-reading approach for the language you chose.]
- [Add the source-supported approach to handling errors or processing input.]

**How I used it:**  
[Explain how the source informed your equivalent program and whether you adapted an example.]

**Related experiment or program:**

- `[path]`

**Report location:**  
`report.md`, Section [number and title]

**Accessed:** 2026-12-05