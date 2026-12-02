use std::{collections::HashMap, sync::LazyLock};

pub mod a;
pub mod b;

const INPUT: [&str;9] = [
    include_str!("input.txt"),
    include_str!("input.txt.0.eg"),
    include_str!("input.txt.1.eg"),
    include_str!("input.txt.2.eg"),
    include_str!("input.txt.3.eg"),
    include_str!("input.txt.4.eg"),
    include_str!("input.txt.5.eg"),
    include_str!("input.txt.6.eg"),
    include_str!("input.txt.7.eg"),
]
.map(str::trim_ascii);

static WAYPOINT_MAP: LazyLock<HashMap<char,Waypoint>> = LazyLock::new(|| {
    "roygbv"
    .chars()
    .enumerate()
    .map(|(x,y)|(y,WAYPOINTS[x]))
    .collect()
});

const WAYPOINTS: [Waypoint; 6] = {
    [
        Red,
        Orange,
        Yellow,
        Green,
        Blue,
        Violet
    ]
};

pub fn distance(input: &str) -> usize {
    input
    .chars()
    .fold((0,Red),|(mut count,start_wp),d| {
        let end_wp = WAYPOINT_MAP[&d];
        count += WP_TO_WP_DIST_MAP[&start_wp][&end_wp];
        (count,end_wp)
    }).0
}

static WP_TO_WP_DIST_MAP: LazyLock<HashMap<Waypoint,HashMap<Waypoint,usize>>> = LazyLock::new(|| {
    WAYPOINTS
    .iter()
    .copied()
    .map(
        |start| 
        (
            start,
            WAYPOINTS
            .iter()
            .copied()
            .map(
                |end| {
                    let unbumped = (end as usize + MODULUS - (start as usize)) % MODULUS;
                    if unbumped == 0 {
                        (end,MODULUS)
                    } else {
                        (end,unbumped)
                    }
                }
            )
            .collect()
        )
    )
    .collect()
});

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}
use Waypoint::*;

const MODULUS: usize = 6;