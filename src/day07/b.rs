use std::collections::{HashMap, HashSet};

use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let x_coord = <&[Locator<f64>] as System<Space<S,X>>>::gauss_jordan_reduction(&F64_LOCATORS[S::SLOT]).extracted().get(&"X").expect("X was not deducible.").clone();
    let y_coord = <&[Locator<f64>] as System<Space<S,Y>>>::gauss_jordan_reduction(&F64_LOCATORS[S::SLOT]).extracted().get(&"X").expect("X was not deducible.").clone();
    if ! S::EXAMPLE {
        println!("X is at: {x_coord},{y_coord}");
    }
}