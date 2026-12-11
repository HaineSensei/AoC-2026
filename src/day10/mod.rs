//! This is deliberately not a sensible way to solve day 10.
//!
//! In part 1, every robot is alone in its own maze with one shelter, so you can just find each
//! robot's shortest path separately and add them up. I thought it'd be more fun to run A* on all
//! of the robots' positions at once. With 12 robots, that's a search through a 12-dimensional
//! space, and it needs about 23GB of memory.
//!
//! Part 2 moves all of the robots together, so a combined search makes more sense there, but
//! storing a copy of the whole grid for every state still doesn't.
//! 
//! Much of this was based on the assumption that some crystals would be breakable in part 2,
//! so I tried to keep the crystal layout part of the mutable state. That didn't turn out to be
//! necessary, so I may come back and share one const copy of each layout instead.
//!
//! I may also split each `Region` into partitions, using the vertical strips of crystals that
//! keep the robots apart. Again, I mostly didn't do this in case those strips could be broken
//! in part 2.

use std::{array::from_fn, borrow::Cow, collections::BTreeMap, fmt::{Debug, Display}, gca, hash::{Hash, Hasher}};

use rustc_hash::FxHashMap;

use crate::shared::{Direction, InputSource, count_appearances_in, count_appearances_in_slice, split_on, split_slice_on};

pub mod a;
pub mod b;

const INPUT: [&str;2] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt")
]
.map(str::trim_ascii);

const LINE_COUNTS<S: InputSource>: usize = count_appearances_in(b'\n', INPUT[S::SLOT]) + 1;
const LINES<S: InputSource>: [&str;gca!(LINE_COUNTS::<S>)] = split_on(b'\n', INPUT[S::SLOT]);

const REGION_COUNTS<S: InputSource>: usize = count_appearances_in_slice(&"",&LINES::<S>) + 1;
const REGIONS_STR<S: InputSource>: [&[&str];gca!(REGION_COUNTS::<S>)] = split_slice_on(&"", &LINES::<S>);

const DYN_REGION<S: InputSource + 'static, const IDX: usize>: &'static dyn RegionTrait = &REGION::<S,IDX>;

// this is much more awkward to build than you'd expect because of the fact that every IDX has to be a const.
const REGIONS<S: InputSource + 'static>: [&'static dyn RegionTrait;gca!(REGION_COUNTS::<S>)] = {
    let mut regions = [DYN_REGION::<S,0>;gca!(REGION_COUNTS::<S>)];
    fill_regions::<S,0>(&mut regions);
    regions
};

// used to make every IDX a const 
const NEXT_IDX<const IDX: usize>: usize = IDX + 1;

// recursive because each layer has to use a *different* const IDX
// which requires recursing through functions with different IDX's.
const fn fill_regions<S: InputSource + 'static, const IDX: usize>(regions: &mut [&'static dyn RegionTrait]) {
    regions[IDX] = DYN_REGION::<S,IDX>;
    if IDX + 1 < REGION_COUNTS::<S> {
        fill_regions::<S,gca!(NEXT_IDX::<IDX>)>(regions);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tile {
    Path,
    Crystal,
    Shelter,
    Robot,
    RoShelter
}
use Tile::*;

impl Tile {
    const fn from(byte: u8) -> Option<Self> {
        match byte {
            b'.' => Some(Path),
            b'#' => Some(Crystal),
            b'S' => Some(Shelter),
            b'@' => Some(Robot),
            _ => None
        }
    }
}

impl Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Path => write!(f, "."),
            Self::Crystal => write!(f, "#"),
            Self::Shelter => write!(f, "S"),
            Self::Robot => write!(f, "@"),
            Self::RoShelter => write!(f, "5")
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"{self:?}")
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Region<const HEIGHT: usize, const WIDTH: usize>{
    data: [[Tile;WIDTH];HEIGHT],
    /// (row, col)'s of the robots, sorted.
    robots: Cow<'static,[(usize,usize)]>,
    /// (row, col)'s of the empty shelters, sorted.
    shelters: Cow<'static,[(usize,usize)]>,
    /// (row, col)'s of the shelters with robots in them, sorted.
    roshelters: Cow<'static,[(usize,usize)]>
}

/// only hashes the robots' positions, since hashing every tile is slow.
impl<const H: usize, const W: usize> Hash for Region<H,W> {
    fn hash<S: Hasher>(&self, state: &mut S) {
        self.robots().hash(state);
    }
}

impl<const H: usize, const W: usize> Debug for Region<H,W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = self.data.map(|row|row.map(|tile|format!("{tile}")).join("")).join("\n");
        write!(f,"{out}")
    }
}

impl<const H: usize, const W: usize> Display for Region<H,W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"{self:?}")
    }
}

impl<const H: usize, const W: usize> Region<H,W> {
    const fn from(str_data: &[&str]) -> Self {
        assert!(str_data.len() == H);
        let data: [[Tile;W];H] = from_fn(
            const|row|{
                assert!(str_data[row].len() == W);
                let bytes = str_data[row].as_bytes();
                from_fn(
                    const move|col|
                    Tile::from(
                        bytes[col]
                    )
                    .unwrap()
                )
            }
        );
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let mut row = 0;
        while row < H {
            let mut col = 0;
            while col < W {
                match data[row][col] {
                    Robot => robots.push((row,col)),
                    Shelter => shelters.push((row,col)),
                    _ => ()
                }
                col += 1;
            }
            row += 1;
        }
        Self{
            data,
            robots: Cow::Borrowed(robots.const_make_global()),
            shelters: Cow::Borrowed(shelters.const_make_global()),
            roshelters: Cow::Borrowed(&[])
        }
    }
}

const REGION_HEIGHT<S: InputSource, const IDX: usize>: usize = REGIONS_STR::<S>[IDX].len();
const REGION_WIDTH<S: InputSource, const IDX: usize>: usize = REGIONS_STR::<S>[IDX][0].len();

const REGION<S: InputSource, const IDX: usize>: Region<gca!(REGION_HEIGHT::<S,IDX>), gca!(REGION_WIDTH::<S,IDX>)> = Region::from(REGIONS_STR::<S>[IDX]);

impl<const H: usize, const W: usize> Region<H,W> {
    
    /// returns the (row, col)'s of the robots.
    fn robots(&self) -> &[(usize, usize)] {
        &self.robots
    }

    /// returns the (row, col)'s of the empty shelters.
    fn shelters(&self) -> &[(usize, usize)] {
        &self.shelters
    }

    /// returns the (row, col)'s of the shelters with robots in them.
    fn roshelters(&self) -> &[(usize, usize)] {
        &self.roshelters
    }

    fn path_or_shelter_around(&self, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> + use<H,W> {
        [
            (row as isize - 1, col as isize),
            (row as isize, col as isize - 1),
            (row as isize + 1, col as isize),
            (row as isize, col as isize + 1)
        ]
        .map(
            |(row,col)|
            if (0..H as isize).contains(&row)
                && (0..W as isize).contains(&col)
                && matches!(self.data[row as usize][col as usize], Path | Shelter)
            {
                Some((row as usize, col as usize))
            } else {
                None
            }
        )
        .into_iter()
        .flatten()
    }

    fn moves_for_robot(self, robot_row: usize, robot_col: usize) -> impl Iterator<Item = Self> {
        self
        .path_or_shelter_around(robot_row, robot_col)
        .map(
            move |(row,col)|{
                let mut region = self.clone();
                region.data[robot_row][robot_col] = Path;
                let robots = region.robots.to_mut();
                robots.retain(|&robot|robot != (robot_row,robot_col));
                region.data[row][col] = match region.data[row][col] {
                    Path => {
                        robots.push((row,col));
                        // equal regions need their robots in the same order.
                        robots.sort_unstable();
                        Robot
                    },
                    Shelter => {
                        region.shelters.to_mut().retain(|&shelter|shelter != (row,col));
                        let roshelters = region.roshelters.to_mut();
                        roshelters.push((row,col));
                        roshelters.sort_unstable();
                        RoShelter
                    },
                    _ => unreachable!()
                };
                region
            }
        )
    }

    /// moves the robot at (row, col) one step, or leaves it where it is if it's blocked.
    fn move_robot(&mut self, row: usize, col: usize, dir: Direction) {
        use Direction::*;
        let (new_row,new_col) = match dir {
            Up => (row - 1,col),
            Down => (row + 1,col),
            Left => (row,col - 1),
            Right => (row,col + 1)
        };
        let target = self.data[new_row][new_col];
        if !matches!(target, Path | Shelter) {
            return;
        }
        // leave the old tile.
        self.data[row][col] = match self.data[row][col] {
            Robot => {
                self.robots.to_mut().retain(|&robot|robot != (row,col));
                Path
            },
            RoShelter => {
                self.roshelters.to_mut().retain(|&roshelter|roshelter != (row,col));
                let shelters = self.shelters.to_mut();
                shelters.push((row,col));
                shelters.sort_unstable();
                Shelter
            },
            _ => unreachable!()
        };
        // enter the new one.
        self.data[new_row][new_col] = match target {
            Path => {
                let robots = self.robots.to_mut();
                robots.push((new_row,new_col));
                robots.sort_unstable();
                Robot
            },
            Shelter => {
                self.shelters.to_mut().retain(|&shelter|shelter != (new_row,new_col));
                let roshelters = self.roshelters.to_mut();
                roshelters.push((new_row,new_col));
                roshelters.sort_unstable();
                RoShelter
            },
            _ => unreachable!()
        };
    }

    fn distance_guess(&self) -> usize {
        let mut robots = self.robots().to_vec();
        let mut shelters = self.shelters().to_vec();
        // minimum total distance for all robots to get to distinct shelters, ignoring crystals.
        // the shelters all share a row, so pairing in column order is optimal.
        robots.sort_unstable_by_key(|&(_,col)|col);
        shelters.sort_unstable_by_key(|&(_,col)|col);
        robots
        .iter()
        .zip(&shelters)
        .map(
            |
                (
                    &(robot_row,robot_col),
                    &(shelter_row,shelter_col)
                )
            |
            robot_row.abs_diff(shelter_row) + robot_col.abs_diff(shelter_col)
        )
        .sum()
    }

    fn distance_guess_broadcast(&self) -> usize {
        let mut robots = self.robots().to_vec();
        let mut shelters = self.shelters().to_vec();
        // minimum total distance for all robots to get to distinct shelters, ignoring crystals.
        // the shelters all share a row, so pairing in column order is optimal.
        robots.sort_unstable_by_key(|&(_,col)|col);
        shelters.sort_unstable_by_key(|&(_,col)|col);
        robots
        .iter()
        .zip(&shelters)
        .map(
            |
                (
                    &(robot_row,robot_col),
                    &(shelter_row,shelter_col)
                )
            |
            robot_row.abs_diff(shelter_row) + robot_col.abs_diff(shelter_col)
        )
        .max()
        .unwrap_or(0)
    }

    /// returns an iterator of all basic moves and the number of instructions required.
    fn basic_moves(&self) -> (Box<dyn Iterator<Item = Self>>, usize) {
        self
        .robots()
        .iter()
        .fold(
            (Box::new(std::iter::once(self.clone())),0),
            |
                (acc,count),
                &(robot_row,robot_col)
            |
            (
                Box::new(
                    acc.flat_map(
                        move |region|
                        region.moves_for_robot(robot_row, robot_col)
                    )
                ),
                count+1
            )
        )
    }

    fn broadcast_moves(&self) -> (impl Iterator<Item = Self>, usize) {
        use Direction::*;
        let mut robots = self.robots().to_vec();
        robots.append(&mut self.roshelters().to_vec());
        let robots = robots;
        let iter = [Up,Down,Left,Right]
        .into_iter()
        .map(
            move |dir|
            robots
            .iter()
            .fold(
                self.clone(),
                |
                    mut region,
                    &(row,col)
                | {
                    region.move_robot(row, col, dir);
                    region
                }
            )
        );
        (iter, 1)
    }

    /// fewest instructions needed to get every robot into a shelter, found using A*.
    /// 
    /// `guess` must never be more than the actual distance.
    fn distance_from_shelters(
        &self,
        guess: impl Fn(&Self) -> usize,
        moves: impl for<'a> Fn(&'a Self) -> (Box<dyn Iterator<Item = Self> + 'a>, usize)
    ) -> usize {
        // best known distance from self to each region.
        let mut best = FxHashMap::from_iter([(self.clone(),0)]);
        // (distance, region)'s left to explore, grouped by estimated total distance.
        let mut frontier = BTreeMap::from([(guess(self),vec![(0,self.clone())])]);
        while let Some(mut bucket) = frontier.first_entry() {
            let Some((distance,region)) = bucket.get_mut().pop() else {
                bucket.remove();
                continue;
            };
            if region.robots().is_empty() {
                return distance;
            }
            // a shorter way here was found after this was pushed.
            if best[&region] < distance {
                continue;
            }
            let (moves,cost) = moves(&region);
            let distance = distance + cost;
            for next in moves {
                if best.get(&next).is_none_or(|&old|distance < old) {
                    best.insert(next.clone(),distance);
                    frontier
                    .entry(distance + guess(&next))
                    .or_default()
                    .push((distance,next));
                }
            }
        }
        panic!("the robots can't all get to shelters")
    }
}

trait RegionTrait {
    fn basic_distance_from_shelters(&self) -> usize;
    fn broadcast_distance_from_shelters(&self) -> usize;
}

impl<const H: usize, const W: usize> RegionTrait for Region<H,W> {
    /// fewest basic instructions needed to get every robot into a shelter.
    fn basic_distance_from_shelters(&self) -> usize {
        self.distance_from_shelters(
            Self::distance_guess,
            |region|
            region.basic_moves()
        )
    }

    /// fewest broadcast instructions needed to get every robot into a shelter.
    fn broadcast_distance_from_shelters(&self) -> usize {
        self.distance_from_shelters(
            Self::distance_guess_broadcast,
            |region|{
                let (moves,cost) = region.broadcast_moves();
                (Box::new(moves),cost)
            }
        )
    }
}

#[cfg(test)]
mod basic_distance_tests {
    use super::{REGION, RegionTrait};
    use crate::shared::{Example, Real};

    #[test]
    fn eg_0_region_0() {
        assert_eq!(REGION::<Example<0>,0>.basic_distance_from_shelters(), 28);
    }

    #[test]
    fn eg_0_region_1() {
        assert_eq!(REGION::<Example<0>,1>.basic_distance_from_shelters(), 36);
    }

    #[test]
    fn eg_0_region_2() {
        assert_eq!(REGION::<Example<0>,2>.basic_distance_from_shelters(), 48);
    }

    #[test]
    fn real_region_0() {
        REGION::<Real,0>.basic_distance_from_shelters();
    }

    #[test]
    #[ignore = "needs about 23GB of memory and takes about 45s on release"]
    fn real_region_1() {
        REGION::<Real,1>.basic_distance_from_shelters();
    }

    #[test]
    fn real_region_2() {
        REGION::<Real,2>.basic_distance_from_shelters();
    }

    #[test]
    fn real_region_3() {
        REGION::<Real,3>.basic_distance_from_shelters();
    }

    #[test]
    fn real_region_4() {
        REGION::<Real,4>.basic_distance_from_shelters();
    }
}

#[cfg(test)]
mod broadcast_distance_tests {
    use super::{REGION, RegionTrait};
    use crate::shared::{Example, Real};

    #[test]
    fn eg_0_region_0() {
        assert_eq!(REGION::<Example<0>,0>.broadcast_distance_from_shelters(), 21);
    }

    #[test]
    fn eg_0_region_1() {
        assert_eq!(REGION::<Example<0>,1>.broadcast_distance_from_shelters(), 16);
    }

    #[test]
    fn eg_0_region_2() {
        assert_eq!(REGION::<Example<0>,2>.broadcast_distance_from_shelters(), 34);
    }

    #[test]
    fn real_region_0() {
        REGION::<Real,0>.broadcast_distance_from_shelters();
    }

    #[test]
    #[ignore = "needs about 11GB of memory and takes about 17s on release"]
    fn real_region_1() {
        REGION::<Real,1>.broadcast_distance_from_shelters();
    }

    #[test]
    fn real_region_2() {
        REGION::<Real,2>.broadcast_distance_from_shelters();
    }

    #[test]
    fn real_region_3() {
        REGION::<Real,3>.broadcast_distance_from_shelters();
    }

    #[test]
    #[ignore = "needs about 14GB of memory and takes about 13s on release"]
    fn real_region_4() {
        REGION::<Real,4>.broadcast_distance_from_shelters();
    }
}
