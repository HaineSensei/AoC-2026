use std::iter::repeat_n;

use crate::shared::{InputSource, frequencies};
use super::*;

pub fn solve<S: InputSource>() {
    let mut freqs = frequencies(INPUT[S::SLOT].chars());
    let mut curr = Red;
    let mut reordered = String::new();
    while !freqs.is_empty() {
        let next = freqs.keys().copied().max_by_key(|c|WP_TO_WP_DIST_MAP[&curr][&WAYPOINT_MAP[c]]).unwrap();
        let count = freqs.remove(&next).unwrap();
        reordered
        .push_str(
            repeat_n(next, count as usize)
            .collect::<String>()
            .as_str()
        );
        curr = WAYPOINT_MAP[&next];
    }
    if S::EXAMPLE {
        match S::SLOT - 1 {
            4 => assert_eq!(reordered,String::from("rrbbyy")),
            5 => assert_eq!(reordered,String::from("rvvvbg")),
            _ => {}
        }
    }
    let distance = distance(&reordered);
    if S::EXAMPLE {
        match S::SLOT - 1 {
            4 => assert_eq!(distance, 32),
            5 => assert_eq!(distance, 33),
            6 => assert_eq!(distance, 55),
            7 => assert_eq!(distance, 103),
            _ => {}
        }
    }
    println!("max reordered distance: {distance}");
}

#[cfg(test)]
mod tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn test_example_4() {
        solve::<Example<4>>()
    }

    #[test]
    fn test_example_5() {
        solve::<Example<5>>()
    }

    #[test]
    fn test_example_6() {
        solve::<Example<6>>()
    }

    #[test]
    fn test_example_7() {
        solve::<Example<7>>()
    }
}
