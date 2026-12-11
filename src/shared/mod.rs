#![allow(unused)]
#![warn(unused_must_use)] 

use std::{collections::HashMap, hash::Hash, marker::Destruct};

use crate::day05::Digit;

pub type Init<T> = Box<dyn FnOnce() -> T + Send>;

pub struct Real;

/// The `N`th example input (0-based).
#[cfg(test)]
pub struct Example<const N: usize>;

/// Selects which input a puzzle runs on: slot 0 is the real input, slot `N + 1` is `Example<N>`.
pub trait InputSource {
    const SLOT: usize;
    const EXAMPLE: bool;
}

impl InputSource for Real {
    const SLOT: usize = 0;
    const EXAMPLE: bool = false;
}

/// use EXAMPLE<{usize::MAX}> for using standard input
#[cfg(test)]
impl<const N: usize> InputSource for Example<N> {
    const SLOT: usize = N.wrapping_add(1);
    const EXAMPLE: bool = true;
}

pub fn frequencies<A: Eq+Hash, B: Iterator<Item = A>>(iter: B) -> HashMap<A, u64> {
    iter.fold(
        HashMap::new(),
        |mut freqs, val| {
            *freqs.entry(val).or_insert(0) += 1;
            freqs
        }
    )
}

pub const fn split_on<const N: usize>(c: u8, s: &str) -> [&str;N] {
    let mut out =  ["";N];
    let mut idx = 0;
    let mut start_idx = 0;
    let input = s;
    let input_len = input.len();
    let input = input.as_bytes();
    let mut out_idx = 0;
    while idx < input_len {
        if input[idx] == c {
            out[out_idx] = input[start_idx..idx].as_ascii().unwrap().as_str();
            start_idx = idx+1;
            out_idx += 1;
        }
        idx += 1;
    }
    assert!(out_idx == N - 1, "split_on: N doesn't match the number of pieces");  
    out[N-1] = input[start_idx..input_len].as_ascii().unwrap().as_str();
    out
}

pub const fn split_slice_on<const N: usize, T: [const] PartialEq + Copy>(x: T, xs: &[T]) -> [&[T];N] {
    let mut out = [xs;N];
    let mut idx = 0; 
    let mut start_idx = 0;
    let input = xs;
    let input_len = input.len();;
    let mut out_idx = 0;
    while idx < input_len {
        if input[idx] == x {
            out[out_idx] = &input[start_idx..idx];
            start_idx = idx+1;
            out_idx += 1;
        }
        idx += 1;
    }
    assert!(out_idx == N - 1, "split_slice_on: N doesn't match the number of pieces"); 
    out[out_idx] = &input[start_idx..input_len];
    out
}

pub const fn split_slice_on_to_maximum<const MAXIMUM: usize, T: [const] Eq + [const] Destruct>(splitter: T, data: &[T]) -> [Option<&[T]>;MAXIMUM] {
    let mut out =  [None;MAXIMUM];
    let mut idx = 0; 
    let mut start_idx = 0;
    let input = data;
    let input_len = input.len();;
    let mut out_idx = 0;
    while idx < input_len {
        if input[idx] == splitter {
            out[out_idx] = Some(&input[start_idx..idx]);
            start_idx = idx+1;
            out_idx += 1;
        }
        idx += 1;
    }
    out[out_idx] = Some(&input[start_idx..input_len]);
    out
}

pub const fn split_on_to_maximum<const MAXIMUM: usize>(c: u8, s: &str) -> [Option<&str>; MAXIMUM] {
    let mut out =  [None;MAXIMUM];
    let mut idx = 0;
    let mut start_idx = 0;
    let input = s;
    let input_len = input.len();
    let input = input.as_bytes();
    let mut out_idx = 0;
    while idx < input_len {
        if input[idx] == c {
            out[out_idx] = Some(input[start_idx..idx].as_ascii().unwrap().as_str());
            start_idx = idx+1;
            out_idx += 1;
        }
        idx += 1;
    }
    out[out_idx] = Some(input[start_idx..input_len].as_ascii().unwrap().as_str());
    out
}

pub const fn count_appearances_in(c: u8, s: &str) -> usize {
    let mut count = 0;
    let mut idx = 0;
    let bytes = s.as_bytes();
    while idx < bytes.len() {
        if bytes[idx] == c {
            count += 1
        }
        idx += 1;
    }
    count
}

pub const fn count_appearances_in_slice<T: [const] PartialEq>(x: &T, xs: &[T]) -> usize {
    let mut count = 0;
    let mut idx = 0;
    let len = xs.len();
    while idx < len {
        if &xs[idx] == x {
            count += 1
        }
        idx += 1;
    }
    count
}

pub const fn find_first_appearance_in(c: u8, s: &str) -> Option<usize> {
    let mut idx = 0;
    let bytes = s.as_bytes();
    let len = bytes.len();
    while idx < len {
        if bytes[idx] == c {
            return Some(idx)
        }
        idx+=1
    }
    None
}

pub const fn parse_as_usize(s: &str) -> Result<usize,&'static str> {
    let mut idx = 0;
    let mut out = 0;
    while idx < s.len() {
        out *= 10;
        out+= Digit::from(s.as_bytes()[idx] as char)?.to_usize();
        idx += 1;
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right
}

impl Direction {
    pub const fn opposite(self) -> Self {
        use Direction::*;
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}
