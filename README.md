# Advent of Code 2026 Solutions

## Requirements

- **Nightly Rust**, for const array/closure features (see the `#![feature]` line in `src/main.rs`). `rust-toolchain.toml` selects it automatically under rustup.
- **Puzzle inputs**, which aren't included: Advent of Code asks that they not be redistributed. Each day loads its inputs from `src/dayNN/` at compile time, so they must exist for the crate to build. See the `include_str!` calls in that day's `mod.rs` for the exact files; typically `input.txt` (your puzzle input) plus one or more example inputs from the puzzle text (`input.txt.eg`, or `input.txt.N.eg` when there are several).

## Running

```sh
cargo run          # runs the day(s) called from main.rs
cargo test         # checks each part against its example answer
cargo test day01   # tests for a single day
```
