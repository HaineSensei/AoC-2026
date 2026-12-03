use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let grid: Grid = INPUT[S::SLOT].parse().unwrap();
    if S::EXAMPLE {
        match S::SLOT - 1 {
            0 | 1 | 2 | 3 | 5 | 7 | 8 | 9 => assert_eq!(grid.size,5),
            4 => assert_eq!(grid.size, 4),
            6 => assert_eq!(grid.size, 7),
            _ => panic!("Unexpected example slot")
        }
    }
    let count = {
        squares(grid.size)
        .filter(
            |&square| 
            grid.covers(square)
        )
        .count()
    };
    if S::EXAMPLE {
        match S::SLOT - 1 {
            0 | 1 | 2 | 3 => assert_eq!(count,1),
            4 | 5 | 6 | 7 => assert_eq!(count,2),
            8 => assert_eq!(count, 5),
            9 => assert_eq!(count, 30),
            _ => panic!("Unexpected example slot")
        }
    } else {
        println!("square count: {count}");
    }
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

    #[test]
    fn eg_4() {
        solve::<Example<4>>()
    }

    #[test]
    fn eg_5() {
        solve::<Example<5>>()
    }

    #[test]
    fn eg_6() {
        solve::<Example<6>>()
    }

    #[test]
    fn eg_7() {
        solve::<Example<7>>()
    }

    #[test]
    fn eg_8() {
        solve::<Example<8>>()
    }

    #[test]
    fn eg_9() {
        solve::<Example<9>>()
    }
}