use std::{sync::LazyLock, collections::HashMap};
use crate::shared::*;

pub mod a;
pub mod b;

const INPUT: [&str;2] = [
    include_str!("input.txt"),
    include_str!("input.txt.eg")
];

static VALUES: [LazyLock<Vec<u64>>;2] = [
    LazyLock::new(||{
        INPUT[0]
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
    }),
    LazyLock::new(||{
        INPUT[1]
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
    }),
];

static FREQUENCIES: [LazyLock<HashMap<u64,u64>>;2] = [
    LazyLock::new(|| {
        frequencies(VALUES[0].iter().copied())
    }),
    LazyLock::new(|| {
        frequencies(VALUES[1].iter().copied())
    }),
];