use std::{hash::Hash, collections::HashMap};

pub struct Real;

#[allow(dead_code)]
pub struct Example;

pub trait InputSource {
    fn slot() -> usize;

    const EXAMPLE: bool;
}

impl InputSource for Real {
    fn slot() -> usize {
        0
    }

    const EXAMPLE: bool = false;
}

impl InputSource for Example {
    fn slot() -> usize {
        1
    }

    const EXAMPLE: bool = true;
}

pub fn frequencies<A: Eq+Hash, B: Iterator<Item = A>>(iter: B) -> HashMap<A, u64> {
    iter.fold(
        HashMap::new(),
        |mut freqs, val| {
            match freqs.get_mut(&val) {
                Some(freq) => {
                    *freq += 1;
                },
                None => {
                    freqs.insert(val,1);
                },
            }
            freqs
        }
    )
}