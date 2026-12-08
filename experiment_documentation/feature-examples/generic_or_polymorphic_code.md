# Sharing

Experiment ID: E13

**Question:**

How can Rust implement functions to operate with whatever type is supplied when we call the function?


**Program:** [View source](../../programs/feature-examples/examples/generic_or_polymorphic_code.rs)

**Command:**
```bash
cargo run --example generic_or_polymorphic_code
```

**Output:**

```text
Woof!
Meow!
Tweet!
Woof!
Meow!
Tweet!
```

**Observation:**

- `Dog`, `Cat`, and `Bird` are three different structs.
- Each struct implements the `SoundMaker` trait.
- Each implementation provides the same method name, `make_sound`, but prints a different message.
- The generic function `make_it_speak` is called three times with references to different concrete types.
- The same function works for `Dog`, `Cat`, and `Bird` because each type implements `SoundMaker`.
- The program then stores all three types in one `Vec<Box<dyn SoundMaker>>`.
- The loop calls `make_sound` on each item in the vector.
- The first three output lines come from the generic function calls.
- The second three output lines come from the vector of trait objects.
- Both approaches produce the same animal specific behavior, even though they organize the values differently.


**Conclusion:**

Rust's mechanism for supporting polymorphic behavior allows different concrete types to provide the same behavior as defined by the trait method. In this example, `Dog`, `Cat`, and `Bird` each implement the `SoundMaker` trait, but each provides its own version of `make_sound`.

The generic function `make_it_speak<T: SoundMaker>` can be called with different concrete types. Rust determines the concrete type for `T` separately at each call, as long as that type implements `SoundMaker`.

Rust can also store different `SoundMaker` types together in a collection using `Box<dyn SoundMaker>`. The vector contains a dog, cat, and bird, and the loop calls the same `make_sound` method on each one. Rust selects the implementation belonging to the actual animal at runtime.

Thus, the generic function demonstrates polymorphism across separate function calls, while the trait object vector demonstrates polymorphism among different types stored in one collection.

**Next step:**

Final Cleanup of Feature Examples


