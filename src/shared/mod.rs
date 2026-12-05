use std::{hash::Hash, collections::HashMap};

pub type Init<T> = Box<dyn FnOnce() -> T + Send>;

pub struct Real;

/// The `N`th example input (0-based).
#[cfg(test)]
pub struct Example<const N: usize>;

/// Selects which input a puzzle runs on: slot 0 is the real input, slot `N + 1` is `Example<N>`.
pub trait InputSource {
    const SLOT: usize;
    const EXAMPLE: bool = Self::SLOT != 0;
}

impl InputSource for Real {
    const SLOT: usize = 0;
}

#[cfg(test)]
impl<const N: usize> InputSource for Example<N> {
    const SLOT: usize = N + 1;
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