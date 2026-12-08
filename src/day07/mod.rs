use std::{array::from_fn, collections::HashSet, hash::Hash, marker::{Destruct, PhantomData}, ops::{Add, Neg, Sub}, str::FromStr, sync::LazyLock};
use linear_systems::*;

use crate::shared::*;

pub mod a;
pub mod b;

const INPUT: [&str;2] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt")
]
.map(str::trim_ascii);

const LINES: [&[&str];2] = [
    &split_on::<{count_appearances_in(b'\n', INPUT[0]) + 1}>(b'\n',INPUT[0]),
    &split_on::<{count_appearances_in(b'\n', INPUT[1]) + 1}>(b'\n',INPUT[1])
];

const LOCATORS: [&[Locator<isize>];2] = [
    &from_fn::<_,{LINES[0].len()},_>(const |idx| Locator::<isize>::from(LINES[0][idx])),
    &from_fn::<_,{LINES[1].len()},_>(const |idx| Locator::<isize>::from(LINES[1][idx]))
];

const F64_LOCATORS: [&[Locator<f64>];2] = [
    &from_fn::<_,{LOCATORS[0].len()},_>(const |idx| Locator::<f64>::from(LOCATORS[0][idx])),
    &from_fn::<_,{LOCATORS[1].len()},_>(const |idx| Locator::<f64>::from(LOCATORS[1][idx])),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Position<T>(T,T);

type ID = &'static str;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Location<T> {
    Specific(Position<T>),
    Relative {
        displacement: Position<T>,
        relative_id: ID
    },
    Between {
        first_id: ID,
        second_id: ID
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Locator<T> {
    id: ID,
    location: Location<T>,
}

impl Locator<isize> {
    const fn from(s: &'static str) -> Self {
        match split_on_to_maximum::<6>(b' ', s) {
            [Some(id), Some("is"), Some("at"), Some(position), None, None] => {
                let [a,b] = split_on(b',',position);
                let position = Position(
                    unsafe {parse_as_usize(a).unwrap_unchecked() } as isize, 
                    unsafe {parse_as_usize(b).unwrap_unchecked() } as isize
                );
                Locator {
                    id,
                    location: Location::Specific(position),
                }
            },
            [Some(id), Some("is"), Some(displacement), Some("from"), Some(relative_id), None] => {
                let [a,b] = split_on(b',',displacement);
                let [a,b] = [a,b].map(
                    const |x| {
                        let absolute = unsafe{ parse_as_usize(&x[1..]).unwrap_unchecked() } as isize;
                        match x.as_bytes()[0] {
                            b'+' => absolute,
                            b'-' => -absolute,
                            _ => unimplemented!()
                        }
                    }
                );
                let displacement = Position(a,b);
                Self {
                    id,
                    location: Location::Relative { displacement, relative_id }
                }
            },
            [Some(id), Some("is"), Some("between"), Some(first_id), Some("and"), Some(second_id)] => Locator { id, location: Location::Between { first_id, second_id } },
            _ => unimplemented!()
        }
    }
}

impl Locator<f64> {
    const fn from(locator: Locator<isize> ) -> Self {
        let Locator{id, location} = locator;
        let location = match location {
            Location::Specific(position) => 
                Location::Specific(Position(position.0 as f64, position.1 as f64)),
            Location::Relative { displacement, relative_id } => 
                Location::Relative { displacement: Position(displacement.0 as f64, displacement.1 as f64), relative_id },
            Location::Between { first_id, second_id } => 
                Location::Between { first_id, second_id },
        };
        Self { id, location }
    }
}

const impl<T: [const] Add + [const] Destruct> Add for Position<T> 
where T::Output : [const] Add
{
    type Output = Position<T::Output>;

    fn add(self, rhs: Self) -> Self::Output {
        Position(self.0 + rhs.0, self.1 + rhs.1)
    }
}

const impl<T: [const] Sub + [const] Destruct> Sub for Position<T> 
where T::Output : [const] Sub
{
    type Output = Position<T::Output>;

    fn sub(self, rhs: Self) -> Self::Output {
        Position(self.0 - rhs.0, self.1 - rhs.1)
    }
}

const impl<'a, T: [const] Add + [const] Destruct> Add for &'a Position<T> 
where 
    &'a T : [const] Add + [const] Destruct,
    <&'a T as Add>::Output : [const] Add
{
    type Output = Position<<&'a T as Add>::Output>;

    fn add(self, rhs: Self) -> Self::Output {
        Position((&self.0) + &rhs.0, (&self.1) + &rhs.1)
    }
}

const impl<'a, T: [const] Sub + [const] Destruct> Sub for &'a Position<T> 
where 
    &'a T : [const] Sub + [const] Destruct,
    <&'a T as Sub>::Output : [const] Sub
{
    type Output = Position<<&'a T as Sub>::Output>;

    fn sub(self, rhs: Self) -> Self::Output {
        Position((&self.0) - &rhs.0, (&self.1) - &rhs.1)
    }
}

const impl<T: [const] Neg + [const] Destruct> Neg for Position<T> {
    type Output = Position<T::Output>;

    fn neg(self) -> Self::Output {
        Position(-self.0, -self.1)
    }
}

const impl<'a, T: [const] Neg + [const] Destruct> Neg for &'a Position<T> 
where 
    &'a T : [const] Neg + [const] Destruct,
    <&'a T as Neg>::Output : [const] Neg
{
    type Output = Position<<&'a T as Neg>::Output>;

    fn neg(self) -> Self::Output {
        Position(-&self.0, -&self.1)
    }
}

static IDS: [LazyLock<HashSet<ID>>;2] = [
    LazyLock::new(||{
        LOCATORS[0]
        .iter()
        .fold(
            HashSet::new(),
            |mut acc, Locator { id, location }| {
                acc.insert(*id);
                match location {
                    Location::Specific(position) => {},
                    Location::Relative { displacement, relative_id } => {
                        acc.insert(*relative_id);
                    },
                    Location::Between { first_id, second_id } => {
                        acc.insert(*first_id);
                        acc.insert(*second_id);
                    },
                }
                acc
            }
        )
    }),
    LazyLock::new(||{
        LOCATORS[1]
        .iter()
        .fold(
            HashSet::new(),
            |mut acc, Locator { id, location }| {
                acc.insert(*id);
                match location {
                    Location::Specific(position) => {},
                    Location::Relative { displacement, relative_id } => {
                        acc.insert(*relative_id);
                    },
                    Location::Between { first_id, second_id } => {
                        acc.insert(*first_id);
                        acc.insert(*second_id);
                    },
                }
                acc
            }
        )
    }),
];

struct X;

struct Y;

trait Dimension{
    const X: bool;
}

impl Dimension for X {
    const X: bool = true;
}
impl Dimension for Y {
    const X: bool = false;
}

struct Space<S: InputSource, D: Dimension>(PhantomData<S>, PhantomData<D>);

impl<S: InputSource, D: Dimension> LinearSpace for Space<S, D> {
    type Variable = ID;

    type Field = f64;

    fn variables() -> impl Iterator<Item = Self::Variable> {
        IDS[S::SLOT].iter().copied()
    }
}

impl<S: InputSource, D: Dimension> Equation<Space<S,D>> for Locator<f64> {
    fn parameter(&self, v: &<Space<S,D> as LinearSpace>::Variable) -> <Space<S,D> as LinearSpace>::Field {
        let Self { id, location } = self;
        match location {
            Location::Specific(position) => {
                if v == id {
                    1.
                } else {
                    0.
                }
            },
            Location::Relative { displacement, relative_id } => {
                if v == id {
                    1.
                } else if v == relative_id {
                    -1.
                } else {
                    0.
                }
            },
            Location::Between { first_id, second_id } => {
                if v == id {
                    2.
                } else if v == first_id || v == second_id {
                    -1.
                } else {
                    0.
                }
            },
        }
    }

    fn result(&self) -> <Space<S,D> as LinearSpace>::Field {
        let Self { id, location } = self;
        match location {
            Location::Specific(position) => {
                if D::X {
                    position.0
                } else {
                    position.1
                }
            },
            Location::Relative { displacement, relative_id } => {
                if D::X {
                    displacement.0
                } else {
                    displacement.1
                }
            },
            Location::Between { first_id, second_id } => 0.,
        }
    }
}