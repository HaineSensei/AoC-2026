use std::{array::from_fn, collections::HashSet, fmt::{Debug, Display}, gca};

use crate::shared::{count_appearances_in, split_on};

pub mod a;
pub mod b;

const INPUT: [&str;10] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt"),
    include_str!("input.eg.1.txt"),
    include_str!("input.eg.2.txt"),
    include_str!("input.eg.0.part1.partial.txt"),
    include_str!("input.eg.1.part1.partial.txt"),
    include_str!("input.eg.2.part1.partial.txt"),
    include_str!("input.eg.0.part2.out.txt"),
    include_str!("input.eg.1.part2.out.txt"),
    include_str!("input.eg.2.part2.out.txt"),
]
.map(str::trim_ascii);

const DIM<const IDX: usize> : usize = count_appearances_in(b'\n', INPUT[IDX]) + 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tile {
    Block,
    Damaged,
    UD,
    LR,
    UL,
    UR,
    DL,
    DR
}
use Tile::*;

impl Tile {
    fn other(self, direction: Direction) -> Result<Direction,()> {
        match self {
            Block => Err(()),
            Damaged => Err(()),
            UD => match direction {
                Up => Ok(Down),
                Down => Ok(Up),
                _ => Err(())
            },
            LR => match direction {
                Left => Ok(Right),
                Right => Ok(Left),
                _ => Err(())
            },
            UL => match direction {
                Up => Ok(Left),
                Left => Ok(Up),
                _ => Err(())
            },
            UR => match direction {
                Up => Ok(Right),
                Right => Ok(Up),
                _ => Err(())
            },
            DL => match direction {
                Left => Ok(Down),
                Down => Ok(Left),
                _ => Err(())
            },
            DR => match direction {
                Down => Ok(Right),
                Right => Ok(Down),
                _ => Err(())
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Direction {
    Up,
    Down,
    Left,
    Right
}
use Direction::*;

impl Direction {
    const fn opposite(self) -> Self {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}


impl Tile {
    const fn from(byte: u8) -> Option<Self> {
        match byte {
            b'#' => Some(Block),
            b'.' => Some(Damaged),
            b'|' => Some(UD),
            b'-' => Some(LR),
            b'J' => Some(UL),
            b'L' => Some(UR),
            b'7' => Some(DL),
            b'F' => Some(DR),
            _ => None
        }
    }

    const fn print_time(self) -> Option<usize> {
        match self {
            Block => Some(0),
            Damaged => None,
            UD => Some(2),
            LR => Some(3),
            UL => Some(13),
            UR => Some(11),
            DL => Some(7),
            DR => Some(5),
        }
    }

    const fn open(self, side: Direction) -> bool {
        match self {
            Block => false,
            Damaged => true,
            UD => match side {
                Up | Down => true,
                _ => false
            },
            LR => match side {
                Left | Right => true,
                _ => false
            },
            UL => match side {
                Up | Left => true,
                _ => false
            },
            UR => match side {
                Up | Right => true,
                _ => false
            },
            DL => match side {
                Down | Left => true,
                _ => false
            },
            DR => match side {
                Down | Right => true,
                _ => false
            },
        }
    }
}

const fn grid_from_input<const IDX: usize>() -> Grid<gca!(DIM::<IDX>)> {
    Grid(split_on::<gca!(DIM::<IDX>)>(b'\n',INPUT[IDX])
    .map(
        const |line| {
            let bytes = line.as_bytes();
            from_fn(
                const |idx| 
                Tile::from(bytes[idx])
                .unwrap()
            )
        }
    ), count_appearances_in(b'#',INPUT[IDX]))
}

/// Grid(grid, number of #'s)
#[derive(Clone, PartialEq, Eq)]
struct Grid<const DIM: usize>([[Tile;DIM];DIM], usize);

impl<const DIM: usize> Grid<DIM> {

    fn damaged(&self) -> impl Iterator<Item = (usize, usize)> {
        (0..DIM)
        .flat_map(
            |row|
            (0..DIM)
            .map(
                move |col|
                (row,col)
            )
        )
        .filter(
            |&(row,col)| 
            self.0[row][col] == Damaged
        )
    }

    /// returns predicted print time in microseconds
    fn predicted_print_time(&self) -> usize {
        (0..DIM)
        .flat_map(
            |row|
            (0..DIM)
            .map(
                move |col|
                (row,col)
            )
        )
        .map(
            |(row,col)|{
                let multiplier = 1 + row + 1000*col;
                multiplier * self.0[row][col].print_time().unwrap_or_default()
            }
        )
        .sum()
    }

    fn open_and_forced_side_for_damaged_index(&self, row: usize, col: usize) -> Result<(HashSet<Direction>, HashSet<Direction>),()> {
        if self.0[row][col] != Damaged {
            return Err(());
        }
        let mut open = HashSet::new();
        let mut forced_open = HashSet::new();
        // could do this with a loop through directions, but eh
        // -- conditions sufficiently awkward I won't.
        // Up
        if row != 0 && self.0[row-1][col].open(Down) {
            open.insert(Up);
            if self.0[row-1][col] != Damaged {
                forced_open.insert(Up);
            }
        }
        // Down
        if row + 1 < DIM && self.0[row+1][col].open(Up) {
            open.insert(Down);
            if self.0[row+1][col] != Damaged {
                forced_open.insert(Down);
            }
        }
        // Left 
        if col != 0 && self.0[row][col-1].open(Right) {
            open.insert(Left);
            if self.0[row][col-1] != Damaged {
                forced_open.insert(Left);
            }
        }
        // Right
        if col + 1 < DIM && self.0[row][col+1].open(Left) {
            open.insert(Right);
            if self.0[row][col+1] != Damaged {
                forced_open.insert(Right);
            }
        }
        Ok((open, forced_open))
    }

    fn loop_length(&self,row:usize,col:usize) -> Option<usize> {
        let mut direction = match self.0[row][col] {
            Block => return None,
            Damaged => return None,
            UD => Up,
            LR => Left,
            UL => Up,
            UR => Up,
            DL => Down,
            DR => Down,
        };
        let mut curr_distance = 0;
        let mut curr_pos = (row,col);
        loop {
            {
                let (row,col) = curr_pos;
                curr_pos = match direction {
                    Up => (row-1,col),
                    Down => (row+1,col),
                    Left => (row,col-1),
                    Right => (row,col+1),
                };
            }
            direction = match self.0[curr_pos.0][curr_pos.1] {
                Block => unreachable!(),
                Damaged => break None,
                x => x.other(direction.opposite()).unwrap()
            };
            curr_distance += 1;
            if curr_pos == (row,col) {
                break Some(curr_distance)
            }
        }
    }

    fn simply_deduce_damaged_index(&self, row: usize, col:usize) -> Result<Option<Tile>,()> {
        let (open, forced_open) = self.open_and_forced_side_for_damaged_index(row, col)?;
        let mut open = match open.len() {
            0 | 1 => return Err(()),
            2 => {
                open.into_iter().collect::<Vec<_>>()
            },
            _ => if forced_open.len() == 2 {
                forced_open.into_iter().collect::<Vec<_>>()
            } else {
                return Ok(None)
            }
        };
        open.sort();
        Ok(
            Some(
                match open.as_array().unwrap() {
                    [Up,Down] => UD,
                    [Up,Left] => UL,
                    [Up,Right] => UR,
                    [Down,Left] => DL,
                    [Down,Right] => DR,
                    [Left,Right] => LR,
                    _ => unreachable!()
                }
            )
        )
    }

    fn potential_for_damaged_index(&self, row: usize, col: usize) -> Result<Vec<Tile>,()> {
        let (open, forced_open) = self.open_and_forced_side_for_damaged_index(row, col)?;
        Ok(
            [UD, UL, UR, DL, DR, LR]
            .into_iter()
            .filter(
                |tile| 
                [Up, Down, Left, Right]
                .iter()
                .all(
                    |direction|{
                        let tile_open = tile.open(*direction);
                        (if tile_open { open.contains(direction) } else {true}) 
                        && if forced_open.contains(direction) { tile_open } else {true}
                    }
                )
            )
            .collect()
        )
    }

    fn simply_deduce(&mut self) -> Result<(),()> {
        let mut damaged = self.damaged().collect::<HashSet<_>>();
        let mut handled: usize = 1;
        while handled != 0 {
            let mut to_remove = HashSet::new();
            for &(row, col) in &damaged {
                if let Some(tile) = self.simply_deduce_damaged_index(row, col)? {
                    self.0[row][col] = tile;
                    to_remove.insert((row,col));
                    if let Some(length) = self.loop_length(row, col) {
                        if length != DIM*DIM - self.1 {
                            return Err(())
                        }
                    }
                }
            } 
            handled = to_remove.len();
            for idx in to_remove {
                let _x = damaged.remove(&idx);
                #[cfg(test)]
                assert!(_x);
            }
        }
        Ok(())
    }

    #[allow(unused)]
    fn simply_deduced(&self) -> Result<Self,()> {
        let mut clone = self.clone();
        clone.simply_deduce()?;
        Ok(clone)
    }

    fn deduce(&mut self) -> Result<(),()> {
        self.simply_deduce()?;
        let pivot = self
            .damaged()
            .min_by_key(
                |&(row,col)|
                self
                .potential_for_damaged_index(row, col)
                .unwrap()
                .len()
            );
        match pivot {
            None => Ok(()), // there are no damaged, so we're done!
            Some((row,col)) => {
                *self = match self.potential_for_damaged_index(row, col)
                .unwrap()
                .into_iter()
                .map(|tile| {
                        let mut clone = self.clone();
                        clone.0[row][col] = tile;
                        clone.deduce()?;
                        Ok(clone)
                    }
                )
                .filter_map(|x: Result<Grid<DIM>, ()>| match x {
                    Ok(x) => Some(x),
                    Err(()) => None
                })
                .next() {
                    Some(x) => x,
                    None => return Err(()),
                };
                Ok(())
            },
        }
    }

    fn deduced(&self) -> Result<Self,()> {
        let mut clone = self.clone();
        clone.deduce()?;
        Ok(clone)
    }
}

impl<const DIM: usize> Display for Grid<DIM> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = String::from("\n");
        for row in self.0 {
            out.push_str(
                row.map(
                    |x| match x {
                        Block => '#',
                        Damaged => '.',
                        UD => '|',
                        LR => '-',
                        UL => 'J',
                        UR => 'L',
                        DL => '7',
                        DR => 'F',
                    }
                )
                .iter()
                .collect::<String>()
                .as_mut_str()
            );
            out.push('\n');
        }
        write!(f,"{}",&out[..out.len()-1])
    }
}

impl<const DIM: usize> Debug for Grid<DIM> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"{self}")
    }
}

#[cfg(test)]
mod logic_tests {
    use super::grid_from_input;

    #[test]
    fn eg_0_partial() {
        let grid_1 = grid_from_input::<1>();
        let grid_4 = grid_from_input::<4>();
        assert_eq!(grid_1.simply_deduced().unwrap(),grid_4);
        assert_eq!(grid_4.predicted_print_time(), 290521);
    }

    #[test]
    fn eg_1_partial() {
        let grid_2 = grid_from_input::<2>();
        let grid_5 = grid_from_input::<5>();
        assert_eq!(grid_2.simply_deduced().unwrap(),grid_5);
        assert_eq!(grid_5.predicted_print_time(), 50104);
    }

    #[test]
    fn eg_2_partial() {
        let grid_3 = grid_from_input::<3>();
        let grid_6 = grid_from_input::<6>();
        assert_eq!(grid_3.simply_deduced().unwrap(),grid_6);
        assert_eq!(grid_6.predicted_print_time(), 1853455);
    }

    #[test]
    fn eg_0_full() {
        let grid_1 = grid_from_input::<1>();
        let grid_7 = grid_from_input::<7>();
        assert_eq!(grid_1.deduced().unwrap(),grid_7);
        assert_eq!(grid_7.predicted_print_time(), 662985);
    }

    #[test]
    fn eg_1_full() {
        let grid_2 = grid_from_input::<2>();
        let grid_8 = grid_from_input::<8>();
        assert_eq!(grid_2.deduced().unwrap(),grid_8);
        assert_eq!(grid_8.predicted_print_time(), 50104);
    }

    #[test]
    fn eg_2_full() {
        let grid_3 = grid_from_input::<3>();
        let grid_9 = grid_from_input::<9>();
        assert_eq!(grid_3.deduced().unwrap(),grid_9);
        assert_eq!(grid_9.predicted_print_time(), 2663193);
    }

    #[test]
    fn eg_1_loop() {
        let grid_2 = grid_from_input::<2>();
        assert_eq!(grid_2.loop_length(0, 0),Some(8));
    }
}