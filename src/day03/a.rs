use crate::shared::InputSource;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Square {
    base_x: usize,
    base_y: usize,
    side_length: usize
}

fn squares_for_side_length(side_length: usize, grid_size: usize) -> impl Iterator<Item = Square> {
    let count = grid_size-side_length;
    (0..count).flat_map(move |base_x|(0..count).map(move |base_y|Square { base_x, base_y, side_length }))
}

fn squares(grid_size: usize) -> Box<dyn Iterator<Item = Square>> {
    let init: Box<dyn Iterator<Item = Square>> = Box::new(std::iter::empty());
    (1..grid_size)
    .fold(
        init,
        |curr_iter,side_length| {
            Box::new(
                curr_iter.chain(
                    squares_for_side_length(side_length, grid_size)
                )
            )
        }
    )
}

impl Grid {
    fn covers_a(&self, Square { base_x, base_y, side_length }: Square) -> bool {
        self.data[base_x][base_y] 
        && self.data[base_x + side_length][base_y] 
        && self.data[base_x][base_y + side_length]
        && self.data[base_x + side_length][base_y + side_length]
    }
}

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
            grid.covers_a(square)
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
        println!("axis-aligned square count: {count}");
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