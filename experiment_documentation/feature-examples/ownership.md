# Ownership

Experiment ID: E08

**Question:** 

What happens to ownership when a `Vec<String>` grocery inventory is passed by value to a function? Can the original vector still be used afterward?

**Prediction**

I predict that passing the `Vec<String>` by value will move ownership of the inventory into the function which will not allow `main` to use it again.

**Program:** 

[View source](../../programs/feature-examples/examples/ownership.rs)

**Command:**

```bash
cargo run --example ownership
```

**Output Evidence**

Before adding the final `println!`, the program ran successfully:

```text
["apples", "bananas", "oranges"]
```

After adding the final `println!` that reused `fruits`, compilation failed:

```text
error[E0382]: borrow of moved value: `fruits`

`receive_inventory(fruits)` moves ownership of the `Vec<String>`.
The later `println!("{:?}", fruits)` attempts to use `fruits` after it was moved.
```

Intentional compile time ownership error by attempting to access a vector from `main` after ownership transferred to function `receive_inventory()`.

**Observation** 

- Passing `fruits` by value transfers ownership to `receive_inventory`.
- Because `Vec<String>` does not implement `Copy`, the original `fruits` variable cannot be used afterward.
- Rust detects this at compile time and suggests borrowing the vector or cloning it.

**Comparison**

- Passing `fruits` transfers ownership. The original variable cannot be used afterward.
- Passing `&fruits` borrows the vector. The function can inspect it, and `main` retains ownership.
- Passing `fruits.clone()` creates an independent copy. The function receives its own vector, while the original remains usable.

Borrowing avoids copying but restricts what the funciton can do. Cloning preserves independent ownership but may use more memory and processing time.

The three different calls:

```rust
receive_inventory(fruits);          // move
receive_inventory(&fruits);         // borrow
receive_inventory(fruits.clone());  // clone
```

The function parameters would need to match each version:

```rust
fn receive_inventory(inventory: Vec<String>)    // move
fn receive_inventory(inventory: &Vec<String>)   // borrow
fn receive_inventory(inventory: Vec<String>)    // clone at call site
```

**Conclusion** 

Passing a `Vec<String>` by value transfers ownership of the vector to the receiving function. Because `Vec<String>` does not implement `Copy`, the original variable cannot be used afterward. Rust detects this at compile time before the program runs.

C++ also supports transferring or copying container values, but Rust makes ownership transfer part of the type system and compiler checks. Python variables generally refer to objects, so this kind of moved value error is not reported in the same way.

**Next step**

Compare ownership transfer with borrowing and cloning, then move on to error handling with `Option` and `Result`.
