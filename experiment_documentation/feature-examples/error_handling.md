# Error Handling

Experiment ID: E09

**Question:**

How does Rust represent missing values, recoverable errors, and unrecoverable errors using `Option`, `Result`, and `panic!`?

**Program:** [View source](../../programs/feature-examples/examples/error_handling.rs)

**Command:**
```bash
cargo run --example error_handling
```

**Evidence:**

Normal run:

```text
Price: 450
Item not found
Quantity: 3
Invalid quantity: invalid digit found in string
```

When the inventory was changed to an empty vector, the program stopped with:

```text
thread 'main' panicked:
Inventory must contain at least one item.
```

**Observation:**

- `Option` represented a price that might be missing with `Some` or `None`
- `Result` represented successful or failed quantity parsingwith `Ok` or `Err`.
- `panic!` stopped the program when an unrecoveralbe condition occured.
- `match` handled the possible `Option` and `Result` outcomes explicitly.

**Conclusion:**

Rust represents missing values and recoverable failures explicitly in the type system. `Option` handles absent values, while `Result` handles operations that may succeedor fail. `panic!` is available for unrecoverable conditions.

Compared with C++ and Python, Rust encourages the programmer to handle expected failures explicitly rather than relying mainly on exceptions or special values such as `null`.

**Next step:**

Experiment and build a program with pattern matching using enums and `match`.

