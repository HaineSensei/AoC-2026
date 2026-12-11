#![feature(const_trait_impl, const_array, ascii_char, const_index, const_convert, const_try, const_closures, const_result_unwrap_unchecked, const_option_ops, const_ops, const_cmp, const_destruct, generic_const_items, gca_min_const_items, gca_const_items, const_heap)]
#![allow(incomplete_features)]

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod shared;

use std::io::{self, IsTerminal, Write};
use std::panic;

use shared::Real;

/// Every solution as `(day, part, solve)`. Unwritten parts are `todo!()` stubs.
const SOLUTIONS: &[(u8, char, fn())] = &[
    (1, 'a', day01::a::solve::<Real>),
    (1, 'b', day01::b::solve::<Real>),
    (2, 'a', day02::a::solve::<Real>),
    (2, 'b', day02::b::solve::<Real>),
    (3, 'a', day03::a::solve::<Real>),
    (3, 'b', day03::b::solve::<Real>),
    (4, 'a', day04::a::solve::<Real>),
    (4, 'b', day04::b::solve::<Real>),
    (5, 'a', day05::a::solve::<Real>),
    (5, 'b', day05::b::solve::<Real>),
    (6, 'a', day06::a::solve::<Real>),
    (6, 'b', day06::b::solve::<Real>),
    (7, 'a', day07::a::solve::<Real>),
    (7, 'b', day07::b::solve::<Real>),
    (8, 'a', day08::a::solve::<Real>),
    (8, 'b', day08::b::solve::<Real>),
    (9, 'a', day09::a::solve::<Real>),
    (9, 'b', day09::b::solve::<Real>),
    (10, 'a', day10::a::solve::<Real>),
    (10, 'b', day10::b::solve::<Real>),
    (11, 'a', day11::a::solve::<Real>),
    (11, 'b', day11::b::solve::<Real>),
    (12, 'a', day12::a::solve::<Real>),
    (12, 'b', day12::b::solve::<Real>),
];

/// Reads selections like `1a`, `7 b` or `12` (both parts) from stdin, one per line, until EOF or `q`.
fn main() {
    let interactive = io::stdin().is_terminal();
    if interactive {
        eprintln!("enter a day and optional part (e.g. 1a, 7 b, 12); q or Ctrl-D to quit");
    }

    let mut lines = io::stdin().lines();
    loop {
        if interactive {
            eprint!("> ");
            let _ = io::stderr().flush();
        }
        let Some(Ok(line)) = lines.next() else { break };
        let line = line.trim();
        match line {
            "" => continue,
            "q" | "quit" => break,
            _ => {}
        }

        let Some((day, part)) = parse_selection(line) else {
            eprintln!("can't parse {line:?}; expected a day 1-12 and optional part a or b, e.g. 1a");
            continue;
        };

        let mut ran = false;
        for &(d, p, solve) in SOLUTIONS {
            if d == day && part.is_none_or(|part| part == p) {
                println!("day {d:02}{p}:");
                // A panicking part (e.g. a `todo!()` stub) shouldn't end the session.
                let _ = panic::catch_unwind(solve);
                ran = true;
            }
        }
        if !ran {
            eprintln!("no solution for day {day}{}", part.map_or(String::new(), String::from));
        }
    }
}

/// Parses `<day>[ ][a|b]`, e.g. `1a`, `01 b` or `12`.
fn parse_selection(s: &str) -> Option<(u8, Option<char>)> {
    let (day, part) = match s.strip_suffix(['a', 'b']) {
        Some(day) => (day.trim_end(), s.chars().last()),
        None => (s, None),
    };
    Some((day.parse().ok()?, part))
}
