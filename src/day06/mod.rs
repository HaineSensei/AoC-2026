use std::{array::from_fn, collections::{HashMap, HashSet}, str::FromStr};

use crate::shared::{count_appearances_in, find_first_appearance_in, parse_as_usize, split_on, split_on_to_maximum};

pub mod a;
pub mod b;

const INPUT: [&str; 2] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt")
]
.map(str::trim_ascii);

#[derive(Clone, Copy, Debug)]
struct Line {
    first: usize,
    rhs: [Option<usize>;4]
}

const impl FromStr for Line {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match find_first_appearance_in(b'-', s) {
            Some(dash_idx) => {
                let first = parse_as_usize(&s[..dash_idx])?;
                let rhs_str = split_on_to_maximum(b',', &s[dash_idx+1..]);
                let rhs_result = rhs_str.map(
                    const |x| x.map(
                        const |x| parse_as_usize(x) 
                    )
                );
                let mut idx = 0;
                while idx < 4 {
                    let x = &rhs_result[idx];
                    if let Some(Err(s)) = x {
                        return Err(*s)
                    }
                    idx+=1;
                }
                let rhs = rhs_result.map(
                    const |x| x.map( const
                        |res|
                        unsafe {res.unwrap_unchecked()}
                    )
                );
                Ok(Self {
                    first,
                    rhs
                })
            },
            None => Err("Invalid line: No hyphen"),
        }
    }
}

const STR_LINES: [&[&str];2] = [
    {
        const LINE_COUNT: usize = count_appearances_in(b'\n', INPUT[0]);
        &split_on::<{LINE_COUNT + 1}>(b'\n', INPUT[0])
    },
    {
        const LINE_COUNT: usize = count_appearances_in(b'\n', INPUT[1]);
        &split_on::<{LINE_COUNT + 1}>(b'\n', INPUT[1])
    }
];

const LINES: [&[Line];2] = [
    &from_fn::<_,{STR_LINES[0].len()},_>(const |idx| {
        let res = Line::from_str(STR_LINES[0][idx]);
        unsafe {
            res.unwrap_unchecked()
        }
    }),
    &from_fn::<_,{STR_LINES[1].len()},_>(const |idx| {
        let res = Line::from_str(STR_LINES[1][idx]);
        unsafe {
            res.unwrap_unchecked()
        }
    }),
];

fn vertex_map(lines: &[Line]) -> HashMap<usize,HashSet<usize>> {
    lines.iter().fold(HashMap::new(),|mut map, line| {
        let first_entry = map.entry(line.first).or_default();
        for value in &line.rhs {
            if let Some(rhs_value) = value {
                first_entry.insert(*rhs_value);
            }
        }
        for value in &line.rhs {
            if let Some(rhs_value) = value {
                map
                .entry(*rhs_value)
                .or_default()
                .insert(line.first);
            }
        }
        map
    })
}