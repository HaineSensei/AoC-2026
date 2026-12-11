//! Regression tests: each solved part's output on the real input must match one of the acceptable
//! outputs recorded in `tests/expected/<selection>/`, one per file. Parts whose output can
//! legitimately vary (e.g. ties printed in any order) get several files.
//!
//! `BLESS=1 cargo test --test regression` adds the current output of each part as another acceptable
//! output if it doesn't already match one. To replace a part's outputs, delete its directory first.
//!
//! A part with no recorded outputs is skipped: its test passes without running the part.

use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

/// Runs the binary with `selection` on stdin, as `echo 1a | cargo run` would, and returns its stdout.
fn run(selection: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_AoC-2026"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(selection.as_bytes()).unwrap();
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}

/// Checks the output against every file in `tests/expected/<selection>/`, or records it when `BLESS` is set.
/// Skips the part if nothing is recorded and `BLESS` isn't set.
fn check(selection: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/expected").join(selection);
    let bless = std::env::var_os("BLESS").is_some();

    let accepted: Vec<String> = match fs::read_dir(&dir) {
        Ok(entries) => entries.map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap()).collect(),
        Err(_) => Vec::new(),
    };
    if accepted.is_empty() && !bless {
        eprintln!("skipping {selection}: {} has no recorded outputs; run with BLESS=1 to record one", dir.display());
        return;
    }

    let actual = run(selection);
    if accepted.contains(&actual) {
        return;
    }

    if bless {
        fs::create_dir_all(&dir).unwrap();
        let path = (0..).map(|i| dir.join(format!("{i}.txt"))).find(|path| !path.exists()).unwrap();
        fs::write(path, &actual).unwrap();
    } else {
        panic!(
            "output for {selection} matches none of the {} accepted outputs in {}\n\
             got:\n{actual}\naccepted:\n{}\n\
             if this output is also correct, run with BLESS=1 to add it",
            accepted.len(),
            dir.display(),
            accepted.join("---\n"),
        );
    }
}

macro_rules! regression {
    ($($(#[$attr:meta])* $name:ident => $selection:literal),* $(,)?) => {
        $( $(#[$attr])* #[test] fn $name() { check($selection) } )*
    };
}

// Add a line when a part is solved. Put `#[ignore = "reason"]` above it to skip it by default.
regression! {
    day01_part1 => "1a",
    day01_part2 => "1b",
    day02_part1 => "2a",
    day02_part2 => "2b",
    day03_part1 => "3a",
    day03_part2 => "3b",
    day04_part1 => "4a",
    day04_part2 => "4b",
    day05_part1 => "5a",
    day05_part2 => "5b",
    day06_part1 => "6a",
    day06_part2 => "6b",
    day07_part1 => "7a",
    day07_part2 => "7b",
    day08_part1 => "8a",
    day08_part2 => "8b",
    day09_part1 => "9a",
    day09_part2 => "9b",
    #[ignore = "needs about 23GB of memory and takes about 50s on release"]
    day10_part1 => "10a",
    #[ignore = "needs about 14GB of memory and takes about 35s on release"]
    day10_part2 => "10b",
}
