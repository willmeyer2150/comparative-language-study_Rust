# Comparative Language Study: Rust

## Abstract

TBD

---

## Introduction to Rust

**Research Questions**
How does Rust's ownership, borrowing, and type system impact program safety, design difficulty, and expressiveness compared with C++?

Programming languages have a particularly complex job. Computer programs are rarely built as a simple set of instructions following logical step by step sequential pathways. A programming language must be equiped to meet a vast array of unique requirements. Consider programs that exhibit deeply concurrent behaviors or contain extensive event driven decisions to execute. Building a language to accomodate these requirements needs deeply thought out syntax and symantics. To raise the bar even further, languages must balance their functionality with being reliable, readable, and function efficiently in numerous environments. In this regard, Rust is intergesting and presents an opportunity to investigate the claims that it can provide system's level performance using compile time ownership, borrowing and type checks to prevent many memory safety errors while also providing a high level of memory safety in its framework.

No one would argue that Rust is an easy language to learn. While it provides strong tools in abstraction, performance, resource use, it is widely known to be a language of high effort to learn. To that end, why would you bother to learn Rust when C++ is already a highly capabable lower level language that might be considered good enough when it comes to a balanced approach to performance and readability? That question is one I will try to answer in this investigation. I will look at how Rust balances flexibility and control with its promise of better safety and reliability. 

When learning a new language, the first thing you should do is get the computer to do something. Rust's documentation recommends the ubiquitous "Hello, world!" program as useful example to quickly write some code and output to the screen.

`println!("Hello, world!");`

All programs have a standard method of writing to the screen. In C++, `std::cout` essentially does the same task using the stream operator, `<<`, meaning, `insert a stream of characters`. Rust distinguishes itself in this regard by assigning the print task to a macro. The `println!` calls a Rust macro by use of the `!` symbol. Rust macros are a unique feature that allow the programmer to generate code to extend Rust syntax. 

Even in the most basic lines of code, while Rust achieves the same basic functionality as C++ in writing to standard output, the statement to execute the instruction is quite different. The syntax looks different and it carries with it a different semantical meaning. The similar functionality paired with quite different execution statements will be a consistent theme in throughout this analysis. Rust attempts to do some very unique things with its methodology that corrects some of the problems with memory leaks and security that C++ is known for. It does this by looking at what C++ already does really well, and adds its own take on how those instructions should be carried out.

---

## Method

### Study Design

- This is a qualitative comparative approach.
- Support for my analysis will come from:
    - small programming experiments
    - larger Rust programs
    - documentation
    - secondary sources such as essays and videos published by real programmers using Rust
- Rust is compared with C++ and Python when discussing syntax, typing, memory management, safety, development difficulty, and performance.
    - Javascript is included only when need to show a contrasting point.

This study will look at the following topics:

- safety and reliability
- performance and resouce control
- expressiveness, readability and development difficulty
- availability and quality of learning resources
- suitability for real world systems programming

### Comparison Criteria

Each language feature or experiment is evaluated by asking the following:

- What does the language allow the programmer to actually create and how is it expressed?
- What errors are detected at compile time and runtime?
- How much actual code is required for manual management of resources?
- What actual effect do Rust features have on safety and performance?
- What were my difficulties in implementing or debugging Rust programs?
- What evidence do I have to support my comparisons?

The difficulty of writing in Rust is based on my own observation from the study. While Rust is commonly known to be a challenging language to master, the point of this analysis is to make claims about performance and/or the real world adoption as supported by documentation or other controlled sources that I could find.

### Programs and Experiments

The experiments are listed in the order of my perception of simplicity to the most complex:

1. "Hello, world!" program to establish the basic Rust toolchain and workflow.
2. Small focused examples to demonstrate specific features:
    - types
    - mutability
    - ownership
    - borrowing
    - copying
    - error handling
    - collections
    - traits 
    - concurrency
3. Basic control flow programs like a guessing the number game.
4. The required common comparison program: a text processing program
5. A Rust strength program emphasizing ownership, borrowing, resource management and `Result`.

Each experiment records some of the following depending on the issue:

- question
- prediciton
- setup
- procedure
- conclusion
- next steps

Experiments are identified by ID's such as E01 and E02.

### Tools and versions

The environment this study was conducted on is:

- macOS Sequoia 15.7.4
- Rust stable toolchain - get current version
- `rustc` (version 1.100.0) and Cargo - get current version
- Visual Studio Code and the terminal
- Git for tracking source files and changes.

Cargo is used to create, build, run, test, format, and check Rust projects. Programs are tested in debug mode unless a performance comparison specifically requires a release build.

### Evidence gathering procedure

Evidence is collected through the following:

- Rust's official documentation and reference guide.
- Writing Rust programs and compiling them for experimentation.
- Evaluating compiler diagnostics and runtime output.
- Tests and debug/release behaviours
- Required substantial programs per the project brief
- Published articles on Rust's technical specifications
- Documented cases of Rust in real systems

For each experiment, the source code, commands, compiler output, runtime output and observations I make are captured. The results are then compared with equivalent implementations in C++ and sometimes Python or JavaScript where applicable.

AI tools are used to learn syntax, explain the language concepts in a friendlier and more approachable manner when the documentation is not completely clear.

---

## Rust Implementation and toolchain

### Installation

- `Rustup` is the standard toolchain installer and manager on both Linux or macOS systems.
- Users can select stable, beta or nightly versions.
- On macOS, Rustup can be installed from the command line:

`$ curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh`

- Building executables requires a linker. On macOS, Apple's command line tools provide the necessary compiler and linker toolchain.
- Some Rust programs use C dependencies, so a C Compiler may also be needed.
- Windows installations are availabe, but this study will focus on macOS.

### Compilation

- Rust is an ahead-of-time compiled language which means before a Rust program runs, its source code is translated directly into native machine code using the official Rust compiler (rustc).
- Similar to C++ in this regard
- Unlike Python or JavaScript are both just-in-time compiled languages which means they use runtime execution.
    - Both are interpreted.
- Rust programs produce a standalone binary executable that generally do not require Rust or Cargo to be installed to run.
    - It can depend on OS libraries.

### Cargo

- Cargo is Rust's build system and package manager.
- It builds code, downloads libraries code depends on, and builds those libraries (dependencies).

Creating a new project with Cargo:

```bash
cargo new hello_cargo
cd hello_cargo
```

- Cargo creates a `Cargo.toml` file and a `src` directory with a `main.rs` file inside.
- Cargo also generates a new Git repository along with a .gitignore file.
- Git files won't be generated if running `cargo new` within an existing Git repository.
- To explicitly select Git, use:

```bash
cargo new --vcs=git
```

Important Cargo Commands

- `cargo new` creates a project.
- `cargo build` builds a project.
- `cargo run` builds and runs a project.
- `cargo check` checks for many errors without producing an executable.
    - It is usually faster than `cargo build` as it does not perform the final code generation step.
    - Does not catch every possible build-time or code generation issue.
- Cargo stores build results in target/debug by default.
    - Release builds go in target/release.

### Packages, Crates and Modules

#### Packages

- A package is a bundle of one or more crates that provides a set of functionality.
- It contains a Cargo.toml file describing how Cargo builds its crates.
- A package can contain multiple binary crates and at mostone library crate. 
    - It msut contain at least one crate.

#### Crates 

- A crate is the smallest unit of code the compiler considers at a time. 
    - It can contain modules defined in one or more files.
- Crates come in two forms:
    - Binary crates compile to executables and have a main function.
    - Library crates provide functionality for other code and do not have a main function.
- A crate root is the source file where the compiler starts building a crate:
    - src/main.rs is the conventional root for a binary crate.
    - src/lib.rs is the conventional root for a library crate.

#### Modules and Use

- Modules organize code within a crate and control its scope and privacy.
- Declare new module with `mod`.
- Items are private by default. Use `pub mod` to make a module pbulci.
    - Items inside it must also be declared `pub` to be public.
- A public module can still contain private implementation details.
    - Mark internal details `pub` as well to make explicitly public.
- The `use` keyword brings a path into scope as a shortcut, reducing repetition.
- Modules let us organize code within a crate for readability and easy reuse. 
    - Defines which parts of it other code can access.


#### Paths

- A path names an item, such as a module, function, or struct
- Paths let code refer to items within a crate, subject to privacy rules.
- Use `use` to bring a path into scope and `pub` to make an item public.

### Tests

---

## Rust's programming features

- features

### Types and Values

#### Static Typing and Type Inference

**Concept**
Explain the Rust feature accurately.

- Rust is a statically typed: every expression and value has a type that the comiler determines or verifies before the program runs.
- Types can be made explicit or they can be inferred by the compiler.
- When many types are possible, the programmer's annotation gives `parse` its target type. Rust infers the generic type from that annotation.

**Small example**
Show the smallest code example that makes the feature visible.

```rust
// inferred as i32
let inferred = 5;

// explicitly declared as u8
let explicit: u8 = 5;

// Type annotation tells Rust that parse should produce a u32
let number: u32 = "42".parse().expect("Not a number:);
```

**Comparison**
Explain the equivalent or alternative in C++ or Python.

- C++ is also statically typed and supports inference through `auto` which is an inference that occurs at compile time.
- Python determines types dynamically at runtime.

**Consequence**
Discuss what the difference means for safety, clarity, flexibility, performance, or difficulty.

- Rust and C++ can detect many type errors before execution. Early error detection is a positive.
- Less runtime type uncertainty.
- Python allows faster experimentation, but moves more errors to runtime.
- Rust requires more annotation or conversion work that in Python.

**Evidence**
Refer to compiler behavior, program output, an experiment, or a documented limitation.

Rust Example: Successful Type Inferrence

```rust
fn main() {
    let inferred = 5;

    println!("{inferred}")
}
```

Program output:
```text
5
```

- The program compiled and ran successfully without declaring a type for `inferred`.
- Rust inferred the type of the integer literal during compilation.
- The default type for an unconstrained integer literal is `i32`.

Example: Incompatible assignment

```rust
fn main() {
    let word: &str = "hello";
    let number: i32 = word;
    println!("{}", number);
}
```

Program output:

```text
`rustc --explain E0308`.
error: could not compile `incompatible_assignment` (bin "incompatible_assignment") due to 1 previous error
```

#### Primitive Types and Literals

**Scalar Types Introduction**

- A scalar type represents a single value. 
- There are four primary scalar types:

1. integers
2. floating-point numbers
3. booleans
4. characters

##### Integer Types

| Length | Signed | Unsigned |
|---|---|---|
| 8-bit | i8 | u8 |
| 16-bit | i16 | u16 |
| 32-bit | i32 | u32 |
| 64-bit | i64 | u64 |
| 128-bit | i128 | u128 |
| Architecture-dependent | isize | usize|

**Concept:** 

- Rust provides fixed-width signed and unsigned integer types.
- Signed and unsigned values are distinct.
- Arithmetic overflows

**Small example:** 

The example tests what happens when u8 value exceeds its maximum value of 255.

```rust
fn main {
    let max_value: u8 = 255;
    let result = max_value + 1; // u8 can only hold values from 0 to 255
    println!("{max_value} + 1 = {result}");
}
```

Run in the default debug profile:

```bash
cargo run
```

Program output:

```text
attempt to add with overflow
```

- In the defaul debug profile, Rust detects the overflow and terminates the program with a panic.
- The println! statement is not reached.

Behavior when run in release mode:

```bash
cargo run --release
```

Program output: 

```text
255 + 1 = 0
```

- Cargo's default release settings disables overflow checks.
- Unsigned arithmetic wraps around.
- The u8 result becomes 0 after exceeding 255.

**Comparison:** 

- Rust provides fixed width integer types such as u8 and i32.
- C++ provides fixed width types such as std::uint8_t, when made available. Unsigned arithmetic wraps, while signed overflow has problematic or undefined behavior.
- Python integers can grow beyond ordinary machine word limits, subject to available memory, so they do not normally overflow at 255 merely because the value is an integer.
- Integer overflow

**Consequence:** 

- Rust's fixed width types make storage size and numeric range explicit, which is useful for systems programming and predictable data representation.
- Tradeoff is that programmers must choose suitable types and handle range limits.
- Rust's debug and release mode differences also mean that explicit methods such as checked_add, wrapping_add or saturating_add are preferred when overflow behavior matters.

##### Floating-Point Types

**Concept**

- Rust has two primitive types for floating-point numbers: f32 and f64.
    - f32 = 32 bits in size
    - f64 = 64 bits in size (default type). On modern CPU's, it's roughly the same speed as f32, but more precise.
- All floating-point types are signed
- Conversions will be fully analyzed later in Implicit and Explicit Conversions.

**Small Example**

- This example combines an inferred f64 value with an explicitly declared f32 value.
- Rust does not implicitly convert between numeric types.
- f32 value must be explicitly cast to f64.

```rust
fn main() {
    let x = 2.0; // f64 (default)
    let y: f32 = 3.0; // f32 (user specified)
    println!("{:.1}", x + y as f64);
}
```

Program output:

```text
5.0
```

- Floating-point numbers are represented according to IEEE-754 standard.

**Comparison**

- Rust provides 2 floating-point types, f32 and f64. The default f64.
- C++ has three fundamental floating point data types: a single-precision float, a double-precision and an extended precision long double.
- C++ also represents floating-point formats defined as IEEE-754 standard.
- C++ does not define the actual size of these types, however there are typical size associated with the three types.
- C++ allows more implicity numeric conversions, while Rust generally requiress the programmer to make conversions explicity.
- Rust's approach makes possible precision changes more visible, but it can require additional syntax.


| Category | C++ Type |	Typical Size |
|---|---|---|
| floating point | float | 4 bytes |
|---| double | 8 bytes |
|---| long double |	8, 12, or 16 bytes |

**Consequence**

- Rust's separate f32 and f64 types make precision and storage choices more explicit.
- Rust's system can prevent accidental conversions, unlike C++.
- Puts more pressure on the programmer to resolve type differences manually.
- f64 provides greater precision than f32 at the cost of twice the storage size, although performance depends on the hardware and the workload.

##### Booleans

**Concept**

- Like other programming languages, booleans in Rust have two values: `true` and `false`.
- Booleans are one byte in size.
- Specify boolean using: `bool`
- Booleans are most commonly used for conditional checks such as `if` statements which strictly require bool expressions.
- Like other types, booleans can be explicitly declared, or implicitly inferred.

**Small Example**

- Rust can infer that `f` and `t` have type `bool`.
- The type annotation on `t` is explicit, while the type of `f` is inferred.


```rust
fn main() {
    let f = false;
    let t: bool = true;
    println!("t = {}, f = {}", t, f);
}
```

Program output:

```text
t = true, f = false
```

**Comparison**

- Both Rust and C++ support `true` and `false` Boolean values.
- Rust requires an `if` condition to have type `bool`.
- C++ alows contextual conversion to `bool`, including conversion through `operator bool`, and also permits conditions such as if (1).

Example

```cpp
if (1) {
    // valid work
}
```

vs.

```rust
if 1 {
    // compile time error
}
```

**Consequence**

- Rust has stricter Boolean conditions preventing accidental use of integers, pointers or custom objects asconditions.
- Rust improves clarity and can prevent unintended behavior, although it requires more explicit code than C++.

##### Characters Types

**Concept**

- Rust's char type is not only the language's most primitive alphabetic type, it also represents one Unicode scalar value, including letters, symbols, emoji, whitespace, and control characters.
- `char` literals are specified with single quotation markets.
- String literals use double quotation marks.
- Rust's `char` type is 4 bytes in size and represents a Unicode scalar value, which means it can represent a lot more than just ASCII.

Valid `char` values in Rust:

    - Accented letters
    - Chinese, Japanese and Korean characters
    - emojis
    - zero-width spaces

- Unicode scalar values range from U+0000 to U+D7FF and U+E000 to U+10FFFF inclusive.
    - A character isn't really a concept in Unicode, so special handling is needed for storing UTF-8 Encoded text with strings.
    - Unicode scalar values exclude the surrogate range U+D800–U+DFFF.

**Small Example**

This example demonstrates declaring char values:

```rust
fn main() {
    let c = 'z'; // implicit declaration
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';
    println!("c = {}, z = {}, heart_eyed_cat = {}", c, z, heart_eyed_cat);
}
```

Program output:

```text
c = z, z = ℤ, heart_eyed_cat = 😻
```

**Comparison**

- Rust's `char` type is a 4 byte Unicode scalar value, while C and C++ `char` types are 1 byte and their interpretation depends on the character encoding.
- Rust represents Unicode scalar values directly, but strings still use variable length UTF-8 encoding.
- Rust is designed to handle full Unicode out of the box including a wide array of special characters.
- Unlike in C, you cannot perform math directly on a `char`. (e.g., 'a' + 1 will not compile, but you can explicitly convert a `char` to an integer representation if needed).

**Consequence**

- Rust's `char` makes Unicode scalar values easy to represent, but a `char` is not necessarily a understood by the user to be a single character. 
- Operations involving grapheme clusters, such as accented characters formed from multiple code points or emoji sequences, require additional handling and an understanding of Unicode.
- UTF-8 also means that string indexing cannot assume one byte per character.

#### Implicit and Explicit Conversions

**Concept**

- Implicit conversion: a broad category when one type becomes another without the programmer writing an explicit conversion.
- Rust supports a limited form of implicit conversion called coercion.
- Coercion occurs automatically only in specific contexts and between specific compatible types.
- Cast: explicit conversion using `as`.
- Parsing: conversion from text using methods such as .parse().
- Coercions apply mainly to compatible references and related types, not ordinary numeric conversions.
- Numeric conversions such as `f32` to `f64` generally require an explicit cast.

```text
Conversions
├── implicit conversions
│   └── Rust coercions
└── explicit conversions
    ├── casts with `as`
    ├── parsing with `.parse()`
    └── library conversions such as `From` and `TryFrom`
```

**Small Example**

**Numeric conversion requires an explicit cast**

This program does no compile because Rust will not implicitly convert `f32` to `f64`:

```rust
fn main() {
    let x: f64 = 2.0;
    let y: f32 = 3.0;

    let total = x + y;
    println!("{total}");
}
```

Correct conversion:

```rust
fn main() {
    let x: f64 = 2.0;
    let y: f32 = 3.0;

    let total = x + y as f64;
    println!("{total}");
}
```

Output:

```text
5
```

**Reference coercion**

This program compiles because Rust automatically coerces `&String` to `&str` when calling `print_text`

```rust
fn print_text(text: &str) {
    println!("{total}");
}

fn main() {
    let message = String::from("hello");
    print_text(&message);
}
```

Output:
```text
hello
```

- Numeric conversion: explicit cast required.
- Reference conversion: limited coercion happens automatically.

**Comparison**

- C++ permits more implicit numeric conversions, such as combining some integer and floating-point types.
- Python performs numeric conversions dynamically at runtime and does not require variables to have declared static types.
- Rust restricts implicit conversions and requires numeric casts to be explicit, while still allowing convernient coercions for compatible references.

**Consequence**

- Rust is more restrictive with conversions which has the side effect of making changes more visible and can prevent accidental loss of precision.
- Reference coercion preserves convenient function calls without requiring the programmer to write every intermediate conversion.
- The tradeoff is additional syntax when working with different numeric types.
- Parsing is explicit and fallible, which makes invalid text input something the programmer must handle.

#### Mutable and Immutable Values

**Concept**

- Rust bindings are immutable by default: once a value is assigned to a binding, that binding cannot be reassigned or used to mutate the value.
- Add `mut` to a binding when its value needs to change.
- Mutability belongs to the binding, rather than being a general property of the value’s type. For example, `let mut x = 5;` allows x to change, while `let x = 5;` does not.
- Shadowing with a new `let` binding can give a name a new value without making the original binding mutable.

**Small Example**

```rust
fn main() {
    let fixed = 5;
    // fixed = 6; // Uncomment this line for a mutability error: cannot assign twice to immutable variable

    let mut changing = 5;
    changing = 6;

    let fixed = fixed + 1; // New binding shadows the earlier `fixed`

    println!("fixed: {fixed}, changing: {changing}");
}
```

**Comparison**

- Rust: Bindings are immutable by default; `mut` explicitly allows reassignment or mutation.
- Python: A name can generally be rebound without a declaration such as `mut`. The distinction between rebinding a name and mutating an object still matters.
- C++: Variables are generally mutable by default; const makes a variable immutable. Rust uses the opposite default.

**Consequence**

- Immutable by default bindings make unintended changes harder and make code easier to reason about.
- When a value is meant to change, `mut` makes that intent visible in the code.
- The rule applies to the binding itself; interior mutability and mutable references introduce more advanced cases that could be discussed separately.

#### Value and Reference Behavior

**Concept**

- Explain how Rust distinguishes values, bindings, ownership, and references.
- Describe moves: assigning or passing a non-`Copy` value transfers ownership.
- Contrast borrowing with ownership transfer:- 
    - &T creates a shared, read-only reference.
    - &mut T creates an exclusive, mutable reference.
- Note that references borrow a value; they do not own it.

**Small Example**

```rust
fn describe(text: &String) {
    println!("{text}");
}

fn main() {
    let message = String::from("hello");
    describe(&message);
    println!("{message}"); // still usable: describe borrowed it
}
```

Contrasted with a move:

```rust
fn take_ownership(text: String) {
    println!("{text}");
}

fn main() {
    let message = String::from("hello");
    take_ownership(message);
    // println!("{message}"); // error: ownership moved
}
```

**Comparison**

- Compare Rust’s behavior with a language that passes or assigns references implicitly, such as Java or Python.
- Ask:
    - Does assignment copy the value, transfer ownership, or copy a reference?
    - Does a function call transfer ownership or borrow?
    - Can the called function change the caller’s data?
- Clarify that Rust references are explicit in the type and call expression, while languages such as Java and Python generally hide reference use for objects.

**Consequence**

- Ownership makes it clear which part of a program is responsible for a value and when it can be used.
- Borrowing allows functions to access data without taking ownership.
- Rust’s borrowing rules prevent dangling references and restrict conflicting access at compile time.
- This can improve memory safety, while requiring programmers to make data access and mutation more explicit.

---

### Variables

#### Variable declarations

- Rust variables are immutable by default. 
- Rust gives the programmer the option to explicitly make variables mutable.
 - This choice to encourages the programmer to write code in a way that takes advantage of the safety and easy concurrency the language offers. 

Immutable Variable Syntax Declartion:

`let x = 5;`

In case the programmer needs greater flexibility, Rust offers a mechanism to declare mutable variables.

Mutable Variable Syntax Declaration:

`let mut x = 5;`

**Concept**

**Small Example**

**Comparison**

**Consequence**

#### Local and Global Scope

**Concept**

**Small Example**

**Comparison**

**Consequence**

#### Shadowing

**Concept**

**Small Example**

**Comparison**

**Consequence**

#### The lifetime of a variable or object

**Concept**

**Small Example**

**Comparison**

**Consequence**

#### When values are copied, shared, moved, or destroyed

**Concept**

**Small Example**

**Comparison**

**Consequence**

### Control Flow

#### Conditional statements or expressions

#### Loops, recursion, or both

#### Pattern matching, when supported

#### The language’s alternative when a familiar control structure is absent

### Functions

#### Function declarations and calls

#### Parameter passing and return values

#### Recursion

#### Functions as values

#### Closures

#### Higher-order functions

### Collections and User-Defined Types

#### The principal collection types, such as arrays, lists, slices, maps, or dictionaries

#### Structures, records, classes, enumerations, or algebraic data types

#### Collection mutability and copying behavior

#### The mechanisms used to model related kinds of values

### Abstraction and Polymorphism

#### Generic programming

#### Interfaces, traits, protocols, or type classes

#### Inheritance or the language’s alternative to inheritance

#### How the language separates an abstraction from its implementation

### Errors and Missing Values

#### Exceptions, error values, or result types

#### The representation of an absent value

#### Compile-time and runtime error detection

#### How a caller is expected to respond to an operation that can fail

### Memory and Resource Management

#### Garbage collection, automatic reference counting, ownership, or another strategy

#### The lifetime of dynamically created objects

#### How the language releases resources

#### Common memory or resource-management errors that the language prevents or permits

### Concurrency

#### Threads, tasks, goroutines, channels, actors, or other concurrency mechanisms

#### How concurrent activities communicate or synchronize

#### Whether the language helps prevent data races

#### A small concurrency example when concurrency is a central feature of the language

---

## Rust's Distinctive Features

- ownership and borrowing
- lifetimes conceptually
- traits and pattern matching
- copying and cloning
- safe concurrency

--

## Programming Evidence

- Focused Feature Examples
- Common Comparison Program
- Rust-Strength Program

---

## Comparative Discussion

- safety
- expressiveness
- learning difficulty
- performance/resource control
- development experience

## Limitations, and Conclusion

---

## References and AI Use Notes