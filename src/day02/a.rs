use crate::shared::InputSource;
use super::*;

pub fn solve<S:InputSource>() {
    let result = distance(INPUT[S::SLOT]);
    if S::EXAMPLE {
        match S::SLOT-1 {
            0 => assert_eq!(result, 16),
            1 => assert_eq!(result, 11),
            2 => assert_eq!(result, 30),
            3 => assert_eq!(result, 35),
            _ => {}
        }
    }
    println!("distance: {result}");
}

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
    }

    #[test]
    fn eg_1() {
        solve::<Example<1>>()
    }

    #[test]
    fn eg_2() {
        solve::<Example<2>>()
    }

    #[test]
    fn eg_3() {
        solve::<Example<3>>()
    }
}
