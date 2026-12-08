# Reference Counting

Experiment ID: E11

**Question:**

How does Rust let multiple parts of a single threaded program share ownership of the same value?



**Program:** [View source](../../programs/feature-examples/examples/reference_counting.rs)

**Command:**
```bash
cargo run --example reference_counting
```

**Evidence:**

```text
after creating a: 1
after creating b: 2
after creating c: 3
after c is dropped: 2
```

**Observation:**

- a is an Rc<List> pointing to the shared list beginning with 5.

- The list stored by a is:

```text
5 -> 10 -> Nil
```

- Rc::strong_count(&a) reports how many strong Rc pointers refer to the shared list.

- After creating a, the count is 1 because only a refers to the list.

- _b begins with 3, and its tail uses Rc::clone(&a). This increases the count to 2.

- _c begins with 4, and its tail also uses Rc::clone(&a). This increases the count to 3.

- Rc::clone(&a) does not make a deep copy of the list. It creates another owner of the same list data.

- When _c goes out of scope, its Rc pointer is dropped automatically. The count decreases from 3 to 2.

- The shared data remains valid because a and _b still refer to it.

- When all the Rc pointers are dropped, the count reaches zero and Rust frees the shared data.

- The #[allow(dead_code)] attribute suppresses a warning about the list fields not being directly read by the program.


**Conclusion:**

Rust normally allows only one owner of a value. `Rc<T>` provides shared ownership for single threaded programs by keeping a reference count. 

In this experiment, three parts of the program temporarily share the same `5 -> 10 -> Nil` list:

- a
- the tail of _b
- the tail of _c

The reference count increases when Rc::clone creates another owner and decreases automatically when an owner goes out of scope. The data is freed only after the final owner is dropped.

`Rc<T>` provides shared ownership for read only data. It is intended for single threaded programs and is not safe for sharing ownership across threads.

Rust also provides other reference-counting types, such as `Arc<T>` for thread-safe sharing across multiple threads.

**Next step:**

Experiment with Sharing.


