# Sharing

Experiment ID: E12

**Question:**

How does Rust allow multiple parts of a program to temporarily read the same value through shared references?


**Program:** [View source](../../programs/feature-examples/examples/sharing.rs)

**Command:**
```bash
cargo run --example sharing
```

**Output:**

```text
Rust and Rust
Rust programming
```

**Observation:**

- A mutable `String` variable `name` is declared.

- `first` and `second` are both bound to shared immutable references to `name` using `&`.

- Both references can be used to read and print the value.

- After the first `println!`, the references are no longer used.

- The owner, `name`, can then mutably borrow itself through `push_str()` and append `" programming"`.

- The updated value is printed successfully.

**Conclusion:**

Rust allows multiple immutable references to temporarily borrow the same value. These references do not own the value and do not increase a reference count. The original variable, `name`, remains the owner.

This differs from `Rc<T>`, which provides shared ownership by keeping track of multiple owning pointers. Shared references are temporary borrows, while `Rc<T>` allows multiple parts of a single-threaded program to own the same data.

**Next step:**

Move on to generic or polymorphic code experiment feature example.


