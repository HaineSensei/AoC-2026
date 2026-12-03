use crate::shared::InputSource;
use super::*;

/// Squares described by their top- (v1) and left- (v2) most vertices.
/// 
/// In the degenerate case of on-axis squares, v1 is top-left vertex, v2 is bottom-left.
/// ```text
/// 0-->x
/// |
/// |
/// V
/// y
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Square {
    v1_x: usize,
    v1_y: usize,
    v2_x: usize,
    v2_y: usize
}

impl Square {
    fn vertices(self) -> [(usize,usize);4] {
        let Self { v1_x, v1_y, v2_x, v2_y } = self;
        let v1 = (v1_x, v1_y);
        let v2 = (v2_x, v2_y);
        let v3 = (v1_x + v2_y - v1_y, v1_y + v1_x - v2_x);
        let v4 = (v2_x + v2_y - v1_y, v2_y + v1_x - v2_x);

        [v1,v2,v3,v4]
    }
}

fn squares(grid_size: usize) -> impl Iterator<Item = Square> {
    (1..grid_size)
    .flat_map(
        move |v2_y|
        (0..grid_size-1)
        .flat_map(
            move |v1_x| {
                let lower = (v1_x + v2_y + 1).saturating_sub(grid_size); // max(0, v1_x + v2_y - grid_size + 1)
                (lower..=v1_x)
                .flat_map(
                    move |v2_x|
                    (lower..v2_y)
                    .map(move |v1_y| {
                        Square { v1_x, v1_y, v2_x, v2_y }
                    })
                )
            }
        )
    )
}

impl Grid {
    fn covers_b(&self, square: Square) -> bool {
        square.vertices().into_iter().all(|(x,y)|self.data[x][y])
    }
}

// boundary conditions:
// v1_y < v2_y,
// v2_x <= v1_x,
// 0 <= v1_y (top-most y)
// 0 <= v2_x (left-most x)
// v3_x = v1_x + v2_y - v1_y < grid_size (right-most x)
// v4_y = v2_y + v1_x - v2_x < grid_size (bottom-most y)
// v2_y in (1..grid_size)
// v1_x in (0..grid_size-1)
// v2_x in (max(v1_x + v2_y - grid_size + 1,0) ..=v1_x)
// v1_y in (max(v1_x + v2_y - grid_size + 1,0) ..v2_y)

pub fn solve<S: InputSource>() {
    let grid: Grid = INPUT[S::SLOT].parse().unwrap();
    if S::EXAMPLE {
        match S::SLOT - 1 {
            0 | 3 | 10 | 11 => assert_eq!(grid.size,5),
            12 | 13 | 14 | 15 => assert_eq!(grid.size, 7),
            _ => panic!("Unexpected example slot")
        }
    }
    let count = {
        squares(grid.size)
        .filter(
            |&square|
            grid.covers_b(square)
        )
        .count()
    };
    if S::EXAMPLE {
        match S::SLOT - 1 {
            0 | 10 | 11 | 12 => assert_eq!(count,1),
            3 => assert_eq!(count, 5),
            13 | 14 => assert_eq!(count, 6),
            15 => assert_eq!(count, 196),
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
    fn eg_3() {
        solve::<Example<3>>()
    }

    #[test]
    fn eg_10() {
        solve::<Example<10>>()
    }

    #[test]
    fn eg_11() {
        solve::<Example<11>>()
    }

    #[test]
    fn eg_12() {
        solve::<Example<12>>()
    }

    #[test]
    fn eg_13() {
        solve::<Example<13>>()
    }

    #[test]
    fn eg_14() {
        solve::<Example<14>>()
    }

    #[test]
    fn eg_15() {
        solve::<Example<15>>()
    }
}
