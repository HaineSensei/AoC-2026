use std::{hash::Hash, collections::HashMap};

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