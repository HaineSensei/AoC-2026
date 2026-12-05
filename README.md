# Advent of Code 2026 Solutions

## Requirements

- **Nightly Rust**, for const array/closure features (see the `#![feature]` line in `src/main.rs`). `rust-toolchain.toml` selects it automatically under rustup. [Why nightly?](#why-nightly)
- **Puzzle inputs**, which aren't included: Advent of Code asks that they not be redistributed. Each day loads its inputs from `src/dayNN/` at compile time, so they must exist for the crate to build. See the `include_str!` calls in that day's `mod.rs` for the exact files; typically `input.txt` (your puzzle input) plus one or more example inputs from the puzzle text (`input.eg.N.txt`, numbered from 0).

## Why nightly?

These solutions are partly practice in writing a lot of `const` Rust: parsing inputs and computing values at compile time even where runtime code would be simpler. When something I want to write needs an unstable feature, I usually turn the feature on and use it rather than look for a stable workaround. Using unstable features on real code is how they get tested.

So the code is sometimes less practical than conventional Rust, and it may hit odd corners of the compiler. That's intended.

## Running

```sh
cargo run                             # prompts for parts to run, e.g. 1a, 7 b, or 12 for both parts
echo 1a | cargo run                   # runs day 1, part a, on the real input
printf '1a\n2\n' | cargo run          # one selection per line
cargo test                            # checks each part against its example answer and recorded real output
cargo test day01                      # tests for a single day
cargo test --test regression          # only checks the recorded real outputs
BLESS=1 cargo test --test regression  # records each listed part's current output as an accepted one
```

Every part is listed in `SOLUTIONS` in `src/main.rs`. Parts that haven't been solved yet are `todo!()` stubs, so running one panics with "not yet implemented".

Regression tests are listed in `regression!` in `tests/regression.rs`. Each part's accepted outputs are in `tests/expected/<part>/`, one per file, so output that can vary (like ties printed in any order) can have several. A part with nothing recorded is skipped, e.g. when the outputs are gitignored. `BLESS=1` only adds outputs that don't already match one; to replace a part's outputs, delete its directory first.
