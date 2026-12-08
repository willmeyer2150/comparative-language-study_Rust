# Pattern

Experiment ID: E10

**Question:**

How does Rust use patterns to check and handle different kinds of values while checking all possible branch cases?

**Program:** [View source](../../programs/feature-examples/examples/pattern_matching.rs)

**Command:**
```bash
cargo run --example pattern_matching
```

**Evidence:**

```text
6
2
Friday is chocolate-chip day!
```

**Observation:**

- Rust uses patterns to bind variables, destructure tuples, and check enum variants.
- The program example uses `let (y, z)` to extract values from a tuple and `if let` to check for `Some` and `Ok` values.

Since `is_Friday` is true, the program executes the Friday branch before the age check.

**Conclusion:**

Rust patterns describe the shape of values (data). They can extract data and determine which conditional branch should run. This example program demonstrates the binding patterns, destructuring of tuples, and `if let` pattern matching. 

Patterns can appear in many other places too. Additional conditional expressions, for loops and function parameters can all have patterns. This feature is useful for being able to exhaustively check every case and for all possible values.

**Next step:**

Explore reference counting.

