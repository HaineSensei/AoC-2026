use std::collections::HashSet;

use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let mut set = HashSet::from([Display::new()]);
    let mut new_set = set.clone();
    while !new_set.is_empty() {
        let mut next_set = HashSet::new();
        for display in new_set.iter() {
            for rule in RULES[S::SLOT] {
                let result = display.apply(*rule);
                if ! set.contains(&result) {
                    set.insert(result);
                next_set.insert(result);
                }
            }
        }
        new_set = next_set;
    }
    let total = set
        .iter()
        .map(|x| x.0)
        .sum::<usize>();
    if S::EXAMPLE {
        if S::SLOT == 1 {
            assert_eq!(total,35332647);
        }
    } else {
        println!("full total: {total}");
    }
}

#[cfg(test)]
mod example_tests {
    use super::*;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
    }
}