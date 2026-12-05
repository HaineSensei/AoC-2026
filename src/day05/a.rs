use std::{collections::HashSet, iter::once, sync::LazyLock};

use itertools::Itertools;

use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let rules = &once(Identity).chain(RULES[S::SLOT].iter().copied()).collect::<Vec<_>>();
    let set = {
        rules
        .iter()
        .flat_map(
            |x|
            rules
            .iter()
            .flat_map(
                move |y|
                rules
                .iter()
                .map(
                    move |z|[x,y,z]
                )
            )
        )
        .map(
            |x|
            <_ as TryInto<[_;3]>>::try_into(x).unwrap()
        )
        .map(
            |xs|
            xs
            .iter()
            .fold(
                Display::new(), 
                |acc,&&x|
                acc.apply(x)
            )
        )
        .map(|x|x.0)
        .collect::<HashSet<_>>()
    };
    #[cfg(test)]
    if S::EXAMPLE {
        if S::SLOT == 1 {
            let mut vec = set.iter().copied().collect::<Vec<_>>();
            vec.sort();
            assert_eq!(vec,EXAMPLE_ANSWER_SET.to_vec());
        }
    }
    let total = set
        .iter()
        .sum::<usize>();
    if S::EXAMPLE {
        if S::SLOT == 1 {
            assert_eq!(total,4268);
        }
    } else {
        println!("total: {total}")
    }
}

#[cfg(test)]
const EXAMPLE_ANSWER_SET_STR: &str = include_str!("input.eg.0.help.reduced.txt");

#[cfg(test)]
const EXAMPLE_ANSWER_SET: [usize;{count_appearances_in(b' ', EXAMPLE_ANSWER_SET_STR) + 1}] = {
    split_on(b' ', EXAMPLE_ANSWER_SET_STR).map(const |x|unsafe {parse_as_usize(x).unwrap_unchecked()})
};

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
    }
}