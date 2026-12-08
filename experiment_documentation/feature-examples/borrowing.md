# Borrowing

Experiment ID: E06

**Question:** 

Can a function inspect a `String` without taking ownership?

**Program:** 

[View source](../../programs/feature-examples/examples/borrowing.rs)

**Command:**

```bash
cargo run --example borrowing
```

**Output Evidence**

```text
Alex
Alex
```

**Observation** 

- `&String` creates an immutable borrow.
- Ownership remains in `main`
- The original remains usable after the function call.
- The program prints the name twice.

**Conclusion** 

Rust allows a function to inspect a value through a reference without taking ownership. This is similar to a non-owning reference in C++, but Rust's borrow checker verifies that the reference is used safely at compile time. Python also passes reference to objects, but it does not enforce Rust's borrowing rules through the compiler.

**Next step**

Compare borrowing with moving ownership
