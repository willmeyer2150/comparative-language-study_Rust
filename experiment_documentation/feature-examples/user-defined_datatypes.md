# User-defined datatypes

Experiment ID: E05
Date added: 2026-12-02
Status: Complete

**Question**

How can I use user-defined datatypes in Rust to model real world objects?

**Code Feature**

User defined types. While there are many types available for definition, this experiment focused  on modelling a real world object (A house) using a struct and a method for calculating price per square foot.

- `struct` defines fields.
- `impl` defines methods.
- `mut` permits field reassignment.
- Integer fields are cast to `f32`.

**Prediction**

I suspect there will be rules of declaration around mutable and immutable variables and/or objects using structs and methods for calculations. 

**Setup**

- Created a project file: examples/user-defined_datatype.rs
- Ran Cargo in the default debug mode.

**Program**

[View the Rust source program](../../programs/feature-examples/examples/user-defined_datatype.rs)

**Output**

```text
1800
425000
236.11111
```

**Build and Run Command**

```bash
cargo run --example user-defined_datatype
```

**Results**

The program compiled and ran successfully and produced the desired output. There were compile time errors discovered along the way as I became more familiar with the syntax required for mutable and immutable variables. 

The House struct stored square footage and selling price as i32 fields. The mut keyword allowed the selling price to be reassigned. The price_per_square_foot method converted both integer fields fo f32 before dividing, which produced a decimal result.

**Conclusion**

Rust uses structs to create user-defined data types that model real world objects, similar to C++. The impl block separates the structure's data from its beahvior by defining methods such as price_per_square_foot.

This experiment also showed me that Rust requires types to be explictly declared when performing arithmetic operations. The integer fields had to be converted to f32 before division. Rust's mut keyword also make mutability explicit, which helps make changes to program state easier to see. 

Successful demonstration of the following:

- use of user-defined data types
- methods
- mutable bindings
- field reassignment
- explicit numeric conversion

**Next step**

Experiment with ownership and borrowing in separate program examples.
