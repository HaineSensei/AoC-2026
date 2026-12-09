use std::{array::from_fn, collections::HashMap, sync::LazyLock};
use crate::shared::{frequencies, Init};

pub mod a;
pub mod b;

const INPUT: [&str;2] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt")
];

#[allow(clippy::type_complexity)]
static VALUES: LazyLock<[LazyLock<Vec<u64>,Init<Vec<u64>>>;INPUT.len()]> = LazyLock::new(|| 
    from_fn(|idx|
        LazyLock::new(
            Box::new(
                move || {
                    INPUT[idx]
                    .lines()
                    .map(|line| line.trim().parse().unwrap())
                    .collect()
                }
            ) as Init<_>
        ),
    )
);

#[allow(clippy::type_complexity)]
static FREQUENCIES: LazyLock<[LazyLock<HashMap<u64,u64>,Init<HashMap<u64,u64>>>;INPUT.len()]> = LazyLock::new(||
    from_fn(|idx|
        LazyLock::new(
            Box::new(
                move || frequencies(VALUES[idx].iter().copied())
            ) as Init<_>
        )
    )
);