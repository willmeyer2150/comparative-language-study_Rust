# Comparative Language Study: Rust

## Abstract

TBD

---

## Introduction to Rust

**working note** 
Rust is an _ahead-of-time compiled_ language, meaning you can compile a program and give the executable to someone else, and they can run it even without having Rust installed.

**Research Questions**
How does Rust's ownership, borrowing, and type system impact program safety, design difficulty, and expressiveness compared with C++?

Programming languages have a particularly complex job. Computer programs are rarely built as a simple set of instructions following logical step by step sequential pathways. A programming language must be equiped to meet a vast array of unique requirements. Consider programs that exhibit deeply concurrent behaviors or contain extensive event driven decisions to execute. Building a language to accomodate these requirements needs deeply thought out syntax and symantics. To raise the bar even further, languages must balance their functionality with being reliable, readable, and function efficiently in numerous environments. In this regard, Rust is intergesting and presents an opportunity to investigate the claims that it can provide system's level performance using compile time ownership, borrowing and type checks to prevent many memory safety errors while also providing a high level of memory safety in its framework.

No one would argue that Rust is an easy language to learn. While it provides strong tools in abstraction, performance, resource use, it is widely known to be a language of high effort to learn. To that end, why would you bother to learn Rust when C++ is already a highly capabable lower level language that might be considered good enough when it comes to a balanced approach to performance and readability? That question is one I will try to answer in this investigation. I will look at how Rust balances flexibility and control with its promise of better safety and reliability. It's ownership and borrowing model promises a great usefulness in demanding architectures, so we will run experiements and checks to see if Rust's notariety holds up. 

When learning a new language, the first thing you should do is get the computer to do something. Rust's documentation recommends the ubiquitous "Hello, world!" program as useful example to quickly write some code and output to the screen.

`println!("Hello, world!");`

All programs have a standard method of writing to the screen. In C++, `std::cout` essentially does the same task using the stream operator, `<<`, meaning, `insert a stream of characters`. Rust distinguishes itself in this regard by assigning the print task to a macro. The `println!` calls a Rust macro by use of the `!` symbol. It also offers a function version of print which uses the same function name, `println`, but without the `!`. Rust macros are a unique feature that allow the programmer to generate code to extend Rust syntax. 

Even in the most basic lines of code, while Rust achieves the same basic functionality as C++ in writing to standard output, the statement to execute the instruction is quite different. The syntax looks different and it carries with it a different semantical meaning. The similar functionality paired with quite different execution statements will be a consistent theme in throughout this analysis. Rust attempts to do some very unique things with its methodology that corrects some of the problems with memory leaks and security that C++ is known for. It does this by looking at what C++ already does really well, and adds its own take on how those instructions should be carried out.

---

## Methods

- Tools and versions
- experiment procedure
- evidence and comparison criteria

---

## Rust Implementation and toolchain

- compilation
- Cargo
- modules
- tests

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

#### Value and Reference Behavior

---

### Variables

Rust makes variables immutable by default, but sometimes a programmer may want to change that functionality for greater flexibility. Rust makes this choice to encourage the programmer to write code in a way that takes advantage of the safety and easy concurrency the language offers. 

Immutable Variable Syntax Declartion:

`let x = 5;`

In case the programmer needs greater flexibility, Rust offers a mechanism to declare mutable variables.

Mutable Variable Syntax Declaration:

`let mut x = 5;`


- Control Flow
- Functions and closures
- Collections and User-Defined Types
    - Structures
    - Records
    - Classes
    - Enumerations: (often called an `Enum`) A Type that can be in one of multiple possible states.
        - Each possible state is a variant. 
    - Algebraic Data Types
- Abstraction and Polymorphism
- Errors and Missing Values
    - How a caller is expected to respond to an operation that can fail
        - Handling potential failure with `Result`
            - Result's variants are `ok` and `Err` 
            - An instance of Result has an expect method that you can call.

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