# Comparative Language Study: Rust

## Abstract

- TBD

## 1. Introduction

### Research question

How does Rust's ownership, borrowing, and type system impact program safety, design difficulty, and expressiveness compared with C++?

### Why compare Rust with C++? 

Programming languages have a particularly complex job. Computer programs are rarely built as a simple set of instructions following logical step by step sequential pathways. A programming language must be equiped to meet a vast array of unique requirements. Consider programs that exhibit deeply concurrent behaviors or contain extensive event driven decisions to execute. Building a language to accomodate these requirements needs deeply thought out syntax and symantics. To raise the bar even further, languages must balance their functionality with being reliable, readable, and function efficiently in numerous environments. In this regard, Rust is intergesting and presents an opportunity to investigate the claims that it can provide system's level performance using compile time ownership, borrowing and type checks to prevent many memory safety errors while also providing a high level of memory safety in its framework.

No one would argue that Rust is an easy language to learn. While it provides strong tools in abstraction, performance, resource use, it is widely known to be a language of substantial effort to learn. So why bother to learn Rust when C++ is already a highly capabable lower level language that many consider a good balance of performance to readability? 

### Scope and thesis

That question is one I will try to answer in this investigation. I will look at how Rust balances flexibility and control with its promise of better safety and reliability. It's ownership and borrowing model promises a great usefulness in demanding architectures, so we will run experiements and checks to see if Rust's notariety holds up. 

STILL NEED A THESIS

Either add one after the experiments, or state it here:
- Rust's compile time checks may improve safety while making some designs harder to express.

### Beginning Example

When learning a new language, the first thing you should do is get the computer to do something. Rust's documentation recommends the ubiquitous "Hello, world!" program as useful example to quickly write some code and output to the screen.

`println!("Hello, world!");`

All programs have a standard method of writing to the screen. In C++, `std::cout` essentially does the same task using the stream operator, `<<`, meaning, `insert a stream of characters`. Rust distinguishes itself in this regard by assigning the print task to a macro. The `println!` calls a Rust macro by use of the `!` symbol. Rust macros are a unique feature that allow the programmer to generate code to extend Rust syntax. 

Even in the most basic lines of code, while Rust achieves the same basic functionality as C++ in writing to standard output, the statement to execute the instruction is quite different. The syntax looks different and it carries with it a different semantical meaning. The similar functionality paired with quite different execution statements will be a consistent theme in throughout this analysis. Rust attempts to do some very unique things with its methodology that corrects some of the problems with memory leaks and security that C++ is known for. It does this by looking at what C++ already does really well, and adds its own take on how those instructions should be carried out.

CHECK - DID YOU?
- Introduce println!("Hello, world!"); as Rust’s basic output example.
- Compare it briefly with std::cout in C++.
- Explain that println! is a macro, and that ! marks a macro call.
- Use the example to introduce your point that similar tasks can have different syntax and semantics in Rust and C++.

---

## 2. Method

### Comparison criteria
### Programs and experiments
### Tools and versions
### Evidence-gathering procedure

---

## 3. Rust’s Implementation and Toolchain

### Compilation and execution
### Cargo and project structure
### Modules and tests

---

## 4. Rust’s General Programming Model

### Types and type inference

#### Static Typing and Type Inference

Rust is a statically typed which means that every expression and value has a type that the compiler determines or verifies before the program runs. Types can be made explicit or they can be inferred by the compiler. When many types are possible, the programmer's annotation gives `parse` its target type. Rust infers the generic type from that annotation.

**Short Examples**

```rust
// inferred as i32
let inferred = 5;

// explicitly declared as u8
let explicit: u8 = 5;

// Type annotation tells Rust that parse should produce a u32
let number: u32 = "42".parse().expect("Not a number:);
```

**How Rust Types Compare with Other Languages**

C++ is also statically typed and supports inference through `auto` which is an inference that occurs at compile time. Python also determines types dynamically at runtime.

**How Rust Distinguishes Itself**

Rust can detect many type errors before execution giving Rust an explicit method for early error detection. This positive attribute leads to less runtime type uncertainty. In contrast, python allows faster experimentation, but moves more errors to runtime. The tradeoff is that Rust requires more annotation or conversion work that in Python or even C++.

**Comparison Criteria**

Successful Rust Type Inferrence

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

Incompatible Rust Assignment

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

#### Implicit and Explicit Conversions

Implicit conversion covers a broad category which describes when one type becomes another without the programmer writing the conversion out explicitly. Rust supports a limited form of implicit conversion called coercion which occurs automatically only in specific contexts and between specific compatible types. Coerccions apply mainly to compatible references and related types, not ordinary numeric conversions. 

Since Rust is a language that prioritizes programming safety at the tradeoff of higher difficulty, most conversions are done explicitly. Numeric conversions such as `f32` to `f64` generally require an explicit cast using `as` keyword. Conversions from text are done by use of methods such as .parse().

**Conversion Hierarchy**

```text
Conversions
├── implicit conversions
│   └── Rust coercions
└── explicit conversions
    ├── casts with `as`
    ├── parsing with `.parse()`
    └── library conversions such as `From` and `TryFrom`
```

**Example of Numeric Conversion (requires an explicit cast)**

This program does not compile because Rust will not implicitly convert `f32` to `f64`:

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

**Example of Reference Coercion**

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

**How Rust Conversion Compares with other Languages**

C++ permits more implicit numeric conversions, such as combining some integer and floating-point types. Python performs numeric conversions dynamically at runtime and does not require variables to have declared static types. Rust restricts implicit conversions and requires numeric casts to be explicit, while still allowing convenient coercions for compatible references.

As a consequence, Rust is more restrictive with conversions which has the side effect of making changes more visible and can prevent accidental loss of precision. Reference coercion preserves convenient function calls without requiring the programmer to write every intermediate conversion. The tradeoff is additional syntax when working with different numeric types. Parsing is explicit and fallible, which makes invalid text input something the programmer must handle.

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

### Variables, mutability, and shadowing
### Control flow and pattern matching
### Functions, closures, and iterators
### Collections and user-defined types
### Errors and missing values

---

## 5. Rust’s Distinctive Design

### Ownership and moves
### Borrowing and references
### Mutable and immutable borrowing
### Lifetimes at a conceptual level
### Copying and cloning
### Traits and generics
### Safe concurrency

---

## 6. Program Evidence

### Focused feature experiments
### Common comparison program
### Rust strength program

---

## 7. Comparative Analysis

### Safety
### Expressiveness
### Learning difficulty
### Performance and resource control
### Development experience

---

## 8. Limitations

---

## 9. Conclusion

---

## References

---

## AI Use Notes