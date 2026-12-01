use std::{sync::LazyLock, collections::HashMap};
use crate::shared::frequencies;

pub mod a;
pub mod b;

const INPUT: &str = include_str!("input.txt");

static VALUES: LazyLock<Vec<u64>> = LazyLock::new(||{
    INPUT
    .lines()
    .map(|line| line.trim().parse().unwrap())
    .collect()
});

static FREQUENCIES: LazyLock<HashMap<u64,u64>> = LazyLock::new(|| {
    frequencies(VALUES.clone().into_iter())
});