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