use std::collections::HashSet;

use super::FREQUENCIES;
use crate::shared::{InputSource};

pub fn solve<S:InputSource>() {
    let frequencies = &FREQUENCIES[S::SLOT];
    let mut values_without_repeats = {
        frequencies
        .keys()
        .cloned()
        .collect::<Vec<_>>()
    };
    values_without_repeats.sort_by_key(|key| -(frequencies[key] as i64));
    let [a,b,c] = values_without_repeats.into_iter().take(3).collect::<Vec<_>>().try_into().unwrap();
    if S::EXAMPLE {
        assert_eq!(HashSet::from([a,b,c]), HashSet::from([76, 57, 43]));
        assert_eq!(a*b*c, 186276);
    }
    println!("top 3: {a}, {b}, {c}");
    println!("product: {}", a*b*c);
}

#[cfg(test)]
mod tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn test_solve_example() {
        solve::<Example<0>>();
    }
}