use std::str::FromStr;

pub mod a;
pub mod b;

const INPUT: [&str; 17] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt"),
    include_str!("input.eg.1.txt"),
    include_str!("input.eg.2.txt"),
    include_str!("input.eg.3.txt"),
    include_str!("input.eg.4.txt"),
    include_str!("input.eg.5.txt"),
    include_str!("input.eg.6.txt"),
    include_str!("input.eg.7.txt"),
    include_str!("input.eg.8.txt"),
    include_str!("input.eg.9.txt"),
    include_str!("input.eg.10.txt"),
    include_str!("input.eg.11.txt"),
    include_str!("input.eg.12.txt"),
    include_str!("input.eg.13.txt"),
    include_str!("input.eg.14.txt"),
    include_str!("input.eg.15.txt"),
]
.map(str::trim_ascii);

#[derive(Clone, PartialEq, Eq, Debug)]
struct Grid {
    size: usize,
    data: Vec<Vec<bool>>
}

impl FromStr for Grid {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let data = s.lines().map(|line|line.chars().map(|c| match c {
            '#' => Ok(true),
            '.' => Ok(false),
            _ => Err(format!("Invalid character in grid: '{c}'"))
        }).collect::<Result<Vec<_>,_>>()).collect::<Result<Vec<Vec<bool>>,_>>()?;
        let size = data.len();
        if ! data.iter().all(|x| x.len() == size) {
            Err("Grid not consistent square".to_string())
        } else {
            Ok(Self { size, data })
        }
    }
}

#[cfg(test)]
mod parse_tests {
    use super::*;
    use crate::shared::{Example, InputSource};

    fn check_size<S: InputSource>() {
        let grid: Grid = INPUT[S::SLOT].parse().unwrap();
        match S::SLOT - 1 {
            0 | 1 | 2 | 3 | 5 | 7 | 8 | 9 | 10 | 11 => assert_eq!(grid.size, 5),
            4 => assert_eq!(grid.size, 4),
            6 | 12 | 13 | 14 | 15 => assert_eq!(grid.size, 7),
            _ => panic!("Unexpected example slot")
        }
    }

    #[test]
    fn eg_0() {
        check_size::<Example<0>>()
    }

    #[test]
    fn eg_1() {
        check_size::<Example<1>>()
    }

    #[test]
    fn eg_2() {
        check_size::<Example<2>>()
    }

    #[test]
    fn eg_3() {
        check_size::<Example<3>>()
    }

    #[test]
    fn eg_4() {
        check_size::<Example<4>>()
    }

    #[test]
    fn eg_5() {
        check_size::<Example<5>>()
    }

    #[test]
    fn eg_6() {
        check_size::<Example<6>>()
    }

    #[test]
    fn eg_7() {
        check_size::<Example<7>>()
    }

    #[test]
    fn eg_8() {
        check_size::<Example<8>>()
    }

    #[test]
    fn eg_9() {
        check_size::<Example<9>>()
    }

    #[test]
    fn eg_10() {
        check_size::<Example<10>>()
    }

    #[test]
    fn eg_11() {
        check_size::<Example<11>>()
    }

    #[test]
    fn eg_12() {
        check_size::<Example<12>>()
    }

    #[test]
    fn eg_13() {
        check_size::<Example<13>>()
    }

    #[test]
    fn eg_14() {
        check_size::<Example<14>>()
    }

    #[test]
    fn eg_15() {
        check_size::<Example<15>>()
    }
}
