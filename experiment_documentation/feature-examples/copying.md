# Copying

Experiment ID: E07

**Question:** 

How does Rust distinguish automatic copying from explicit cloning?

**Program:** 

[View source](../../programs/feature-examples/examples/copying.rs)

**Command:**

```bash
cargo run --example copying
```

**Output Evidence**

```text
10
10
Ana
Ana
```

**Observation** 

- `i32` implements the `copy` trait, so assigning it creates another usable value.
- `String` does not implement `copy` and requires `.clone()`.
- `clone()` creates a separate owned `string`
- Both strings remain usable after cloning

**Conclusion** 

Rust automatically copies simple values such as integers when their types implement `copy`. Larger owned values such as `string` require and explicit `.clone()` when an independent copy is needed. C++ generally copies primitive values and can copy strings through assignment, while Python assignment usually creates another reference to the same object rather than an independent copy.

**Next step**

Use `ownership.rs` to compare copying and cloning with moving ownership.
