## Simple approach

Use Rust’s `Instant`:

```rust
use std::time::Instant;

let start = Instant::now();

// Run the sequential or parallel analysis here.
// Do not print summaries inside the timed section.

let elapsed = start.elapsed();

println!("Elapsed time: {:?}", elapsed);
```

Measure two versions:

```text
sequential analysis → elapsed time
parallel analysis   → elapsed time
```

Use release mode:

```bash
cargo run --release -- input/file1.log input/file2.log
```

Debug builds are slower and less representative.

## Important benchmark rules

- Use the exact same files for both versions.
- Use files large enough for timing to matter.
- Run each version several times.
- Do not include report printing in the timed section.
- File-system caching can affect results.
- Creating threads has overhead, so parallel processing may be slower for tiny files.

A useful experiment would be:

```text
Input: several large log files
Runs: 5 sequential and 5 parallel runs
Measure: elapsed analysis time
Compare: average or typical time
```

Possible conclusion:

The parallel version demonstrates that Rust can safely distribute independent file analyses across worker threads. The files used in this experiment were too small to establish a meaningful performance improvement, so no speedup claim is made.