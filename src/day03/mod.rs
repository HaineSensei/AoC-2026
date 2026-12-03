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
