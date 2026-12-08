# Filtering Scores with Closure

Experiment ID: E04
Date added: 2026-11-30
Status: Complete

**Question:** 

How does Rust use a closure with a higher order funciton to process a collection?

**Code Feature**

Closure and higher order function. The closer |score| *score >= 70 supplies a condition to .filter(). The method is higher order because it accepts that closure as an argument.

**Prediction**

I expect .filter() to keep scores greater than or equal to 70 and discard lower scores. The resulting output vector should be: [72, 85, 91, 88].

**Setup**

- Created a feature-examples project. 
- Created a subfolder for examples.
- Created a project file: examples/closure.rs
- Ran Cargo in the default debug mode.

**Program**

[View the Rust source program](../../programs/feature-examples/examples/closures.rs)

**Build and Run Command**

```bash
cargo run --example closures
```

**Output**:

```text
Scores: [72, 85, 91, 64, 88]
Passing scores: [72, 85, 91, 88]
Passing average: 84.0
```

**Results**

The expression written to collect and process the scores used a chain of methods. This was unfamiliar at first. The chain starts with scores, visits its items with .iter(), copies the integer values with .copied(), keeps the passing values with .filter(...), and gathers them into a vector with .collect(). The Vec<i32> type annotation tells Rust what collection type to produce.

The closure's parameter is written `score`. Because .filter() checks items be reference, `score` is a reference to an integer here. `*score` accesses the integer for the comparison.

C++ also has lambdas that can be passed to algorithms such as `std::copy_if`. Python can express similar filtering with filter() and a lambda, or with a list comprehension. 

**Conclusion** 

Successful build and run.

This experiment is designed to show that a Rust closure can provide a condition to a method for processing a collection, i.e., scores. The run confirmed the closure selects the predicted scores.

**Next Steps**

Move on to user-defined datatypes.

