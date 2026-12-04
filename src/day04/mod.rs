use std::{ops::{Index, IndexMut}, str::FromStr};

pub mod a;
pub mod b;

const INPUT: [&str;3] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt"),
    include_str!("input.eg.1.txt")
]
.map(str::trim_ascii);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
use Colour::*;

struct Code {
    len: usize,
    data: Vec<Option<Colour>>
}

impl FromStr for Code {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(
            Self {
                len: s.len(), 
                data: {
                    s
                    .chars()
                    .try_fold(
                        Vec::new(), 
                        |mut acc,c| {
                            acc.push(
                                match c {
                                    'r' => Some(Red),
                                    'o' => Some(Orange),
                                    'y' => Some(Yellow),
                                    'g' => Some(Green),
                                    'b' => Some(Blue),
                                    'v' => Some(Violet),
                                    '?' => None,
                                    c => return Err(format!("unexpected char: '{c}'"))
                                }
                            );
                            Ok(acc)
                        }
                    )?
                }
            }
        )
    }
}

struct PartialCodeWithRepeat {
    len: usize,
    repeat: usize,
    data: Vec<Option<Colour>>
}

impl Index<usize> for PartialCodeWithRepeat {
    type Output = Option<Colour>;

    fn index(&self, index: usize) -> &Self::Output {
        let Self { len, repeat, data } = self;
        if index >= *len {
            panic!("Index out of bounds.");
        }
        &data[index%*repeat]
    }
}

impl IndexMut<usize> for PartialCodeWithRepeat {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let Self { len, repeat, data } = self;
        if index >= *len {
            panic!("Index out of bounds.");
        }
        &mut data[index%*repeat]
    }
}

impl PartialCodeWithRepeat {
    fn create_freeest(repeat: usize, Code { len, data: in_data }: &Code) -> Option<Self> {
        in_data.iter().enumerate().try_fold(
            Self { len: *len, repeat, data: vec![None; repeat] },
            |mut acc: PartialCodeWithRepeat,(idx,value)|
            match value {
                Some(colour) => match &mut acc[idx] {
                    Some(existing_colour) => if existing_colour == colour {
                        Some(acc)
                    } else {
                        None
                    },
                    x => {
                        *x = Some(*colour);
                        Some(acc)
                    },
                },
                None => Some(acc),
            }
        )
    }

    fn create_min_freeest(code: &Code) -> Self {
        (1..)
        .filter_map(
            |repeat|
            PartialCodeWithRepeat::create_freeest(repeat, code)
        )
        .next()
        .unwrap()
    }
}

#[cfg(test)]
pub mod code_generation {
    use super::*;

    impl PartialCodeWithRepeat {
        pub fn to_code(&self) -> Code {
            let data = (0..self.len).map(|idx|self[idx]).collect();
            Code { len: self.len, data }
        }
    }

    impl Code {
        pub fn matches(&self, other: &Self) -> bool {
            if self.len != other.len {
                return false
            }
            (0..self.len).all(|idx|match (self.data[idx], other.data[idx]) {
                (Some(x),Some(y)) => x == y,
                _ => true
            })
        }
    }
}