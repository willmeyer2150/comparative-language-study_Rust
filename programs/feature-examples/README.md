# Feature Examples: Rust Language Feature Demonstrations

## 1. Program Overview

### Purpose

For the feature examples, I chose to create a small Rust playground for demonstrating core language features through independently runnable examples. Each example isolates a concept such as ownership, borrowing, pattern matching, error handling, closures, reference counting, user-defined types, or polymorphism. This collection supports the comparative language study by showing how Rust expresses these features and how its compiler enforces safety, clear ownership, and predictable behavior.

### Program category

- Feature examples for syntax and semantics understanding

### Source code

- Main source: [`src/main.rs`](src/main.rs)
- Supporting source: [`examples/`](examples/), containing one independent Cargo example for each feature demonstration
- Input files: None

### Development notebook

- Experiment notes:
  - [`borrowing.md`](../../experiment_documentation/feature-examples/borrowing.md)
  - [`closures.md`](../../experiment_documentation/feature-examples/closures.md)
  - [`copying.md`](../../experiment_documentation/feature-examples/copying.md)
  - [`error_handling.md`](../../experiment_documentation/feature-examples/error_handling.md)
  - [`generic_or_polymorphic_code.md`](../../experiment_documentation/feature-examples/generic_or_polymorphic_code.md)
  - [`ownership.md`](../../experiment_documentation/feature-examples/ownership.md)
  - [`pattern_matching.md`](../../experiment_documentation/feature-examples/pattern_matching.md)
  - [`reference_counting.md`](../../experiment_documentation/feature-examples/reference_counting.md)
  - [`sharing.md`](../../experiment_documentation/feature-examples/sharing.md)
  - [`user-defined_datatypes.md`](../../experiment_documentation/feature-examples/user-defined_datatypes.md)

### Current status

- [X] Builds successfully
- [X] Runs successfully
- [X] Unit tests not in place (the package currently contains zero automated tests)
- [X] Sample input/output recorded
- [X] Documentation complete

---

## 2. What These Programs Do

These are small, independent Rust programs. Each example demonstrates one language feature through a focused piece of code and prints the result when run.

The programs:

1. Define a small example for a specific Rust feature.
2. Compile the example with Cargo and Rust's type and safety checks.
3. Run the example's demonstration code.
4. Print output showing how the feature behaves.

### Problems addressed

This collection of programs allowed me to explore how Rust expresses common programming concepts in ownership and borrowing, error handling and optional values, pattern matching and polymorphism, and how Rust manages shared data and copying.

---

## 3. Building and Running the Programs

### Requirements

- Rust toolchain with Cargo
- Rust edition 2024
- No external dependencies

### Build

Run these commands from:

```text
programs/feature-examples
```

Build the default binary:

```bash
cargo build
```

Build all feature example programs:

```bash
cargo build --examples
```

For an optimized build:

```bash
cargo build --release
```

### Run

Run the default binary:

```bash
cargo run
```

The default binary prints `Hello, world!`. 

The feature demonstrations are separate Cargo examples. Run one by its filename without the `.rs` extension:

```bash
cargo run --example borrowing
```

Available examples:

```text
borrowing
closures
copying
error_handling
generic_or_polymorphic_code
ownership
pattern_matching
reference_counting
sharing
user-defined_datatype
```

All examples exit successfully in their current default state and print a small
demonstration result. The `error_handling` example also contains a `panic!` path; uncomment the empty-inventory declaration in its source to use it.

### Run Tests

```bash
cargo test
```

The package currently has no automated tests, so `Cargo` reports zero tests.

### Optional validation

```bash
cargo check --all-targets
cargo clippy --all-targets
cargo fmt --check
```

---

## 4. Input and Output

### Input format

These programs do not accept command-line arguments or input files. Each example
uses fixed values defined in its source code to demonstrate a specific Rust
feature.

Run an example with:

```bash
cargo run --example borrowing
```

### Input Validation

External input validation does not apply. Some examples demonstrate how Rust handles missing values, parsing errors, ownership errors, and panics through hard coded cases in the source code.

### Sample Output

Each example prints a small result related to the feature it demonstrates. For example:

```text
Alex
Alex
```

The `borrowing` example prints the same name twice because in the program borrowing does not transfer ownership. Other examples print results involving closures, pattern matching, error handling, reference counting, copying, or user-defined types.

---

## 5. Rust Language Features Demonstrated

| Rust feature | Where it appears | What it demonstrates |
| ------------ | ---------------- | -------------------- |
| Ownership | [`examples/ownership.rs`](examples/ownership.rs) | Shows how passing a `Vec<String>` to a function transfers ownership. |
| Borrowing | [`examples/borrowing.rs`](examples/borrowing.rs) | Shows how a function can read a borrowed value without taking ownership. |
| Shared and mutable borrowing | [`examples/sharing.rs`](examples/sharing.rs) | Shows multiple immutable borrows followed by a mutable use of the value. |
| Copying and cloning | [`examples/copying.rs`](examples/copying.rs) | Compares automatic copying of `i32` values with explicit cloning of `String` values. |
| Error handling | [`examples/error_handling.rs`](examples/error_handling.rs) | Demonstrates `Option`, `Result`, parsing errors, and panic behavior. |
| Pattern matching | [`examples/pattern_matching.rs`](examples/pattern_matching.rs) | Demonstrates tuple destructuring and matching `Option` and `Result` values. |
| Closures and iterators | [`examples/closures.rs`](examples/closures.rs) | Uses a closure with iterator methods to filter and collect values. |
| User-defined data types | [`examples/user-defined_datatype.rs`](examples/user-defined_datatype.rs) | Defines a `struct` and an `impl` method that operates on it. |
| Generics and traits | [`examples/generic_or_polymorphic_code.rs`](examples/generic_or_polymorphic_code.rs) | Demonstrates trait implementations, generic functions, and trait objects. |
| Reference counting | [`examples/reference_counting.rs`](examples/reference_counting.rs) | Uses `Rc<T>` to share ownership and track the number of owners. |

Each feature is supported by a related experiment note:

- [`borrowing.md`](../../experiment_documentation/feature-examples/borrowing.md)
- [`closures.md`](../../experiment_documentation/feature-examples/closures.md)
- [`copying.md`](../../experiment_documentation/feature-examples/copying.md)
- [`error_handling.md`](../../experiment_documentation/feature-examples/error_handling.md)
- [`generic_or_polymorphic_code.md`](../../experiment_documentation/feature-examples/generic_or_polymorphic_code.md)
- [`ownership.md`](../../experiment_documentation/feature-examples/ownership.md)
- [`pattern_matching.md`](../../experiment_documentation/feature-examples/pattern_matching.md)
- [`reference_counting.md`](../../experiment_documentation/feature-examples/reference_counting.md)
- [`sharing.md`](../../experiment_documentation/feature-examples/sharing.md)
- [`user-defined_datatypes.md`](../../experiment_documentation/feature-examples/user-defined_datatypes.md)

---

## 6. Important Design Decision

### Decision

I organized the project as one Cargo package containing multiple small,
independent example programs. Each example focuses on one Rust feature and is
based on a canonical implementation from the Rust documentation.

I selected this design because separate examples make each feature easier to
read, run, and compare. The ultimate goal was to achieve standard Rust behavior with simple isolated examples.

---

## 7. Comparison with Python

### Comparison topics

| Topic | Rust implementation | Python comparison |
| ------- | ------------------- | ---------------- |
| Ownership and borrowing | Rust tracks ownership and borrowing at compile time and prevents invalid use of values. | Python manages object lifetime automatically and allows multiple references to the same object. |
| Error and optional values | Rust uses explicit types such as `Option<T>` and `Result<T, E>` to represent missing values and recoverable errors. | Python commonly uses `None` for missing values and exceptions for errors. |
| Types and polymorphism | Rust checks types at compile time and uses traits and generics to define shared behavior. | Python uses dynamic typing and commonly relies on duck typing or inheritance. |

### Main comparison

These examples demonstrate concepts that are often handled more implicitly in
Python. Rust requires ownership, borrowing, types, and many possible error
states to be represented explicitly in the program. The equivalent Python
examples would generally use automatic memory management, dynamic types,
`None`, exceptions, and ordinary functions or classes.

Rust differs because many invalid operations are rejected before the program
runs. The equivalent Python design would likely be shorter and more flexible,
but some errors would only appear during execution.

### Practical consequence

Rust's explicit rules improve compile-time safety and make resource and error
behavior more predictable. Python usually requires less code and is quicker to
experiment with, but it provides fewer compile-time guarantees about ownership,
types, and invalid values.

---

## 8. Difficulty Encountered

### Challenge

The main challenge was learning new Rust syntax and understanding how features work together. In particular, I had to become more comfortable with `match`, method chaining, variable mutability, ownership, and closures.

Most examples required revisions after compiler errors flagged incorrect
ownership or mutability assumptions. I also had to adjust to the syntax for
closures, pattern matching, and chained iterator operations.

### Resolution

I resolved these difficulties by working with one feature at a time, reading the
compiler messages, and comparing each example with canonical Rust examples.

### What I learned

I learned that Rust requires ownership, mutability, and possible outcomes to be made explicit. This makes the syntax more detailed than languages I already know, but the compiler feedback helped me understand how the program manages values and prevents unsafe operations.

---

## 9. Useful Rust Feature

### Feature

Ownership and borrowing.

### Why it was useful

Ownership and borrowing made it clear which part of the program was using each
value and whether a function was allowed to modify or take ownership of it.
This helped prevent unnecessary copying and invalid use of values.

### Example

The `borrowing.rs` example passes `&customer_name` to `show_name`, allowing
`customer_name` to be used again after the function call. The program compiles
successfully while demonstrating this borrowing behavior.