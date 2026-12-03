use std::str::FromStr;

pub mod a;
pub mod b;

const INPUT: [&str; 11] = [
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

impl Grid {
    fn covers(&self, Square { base_x, base_y, side_length }: Square) -> bool {
        self.data[base_x][base_y] 
        && self.data[base_x + side_length][base_y] 
        && self.data[base_x][base_y + side_length]
        && self.data[base_x + side_length][base_y + side_length]
    }
}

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
