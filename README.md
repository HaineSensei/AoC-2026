# Advent of Code 2026 Solutions

## Requirements

- **Rust 1.85 or newer** (edition 2024).
- **Puzzle inputs**, which aren't included: Advent of Code asks that they not be redistributed. Each day loads its inputs from `src/dayNN/` at compile time, so they must exist for the crate to build. See the `include_str!` calls in that day's `mod.rs` for the exact files; typically `input.txt` (your puzzle input) and `input.txt.eg` (the example from the puzzle text).

## Running

```sh
cargo run          # runs the day(s) called from main.rs
cargo test         # checks each part against its example answer
cargo test day01   # tests for a single day
```
