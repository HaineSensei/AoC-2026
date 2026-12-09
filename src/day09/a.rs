use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let mut grid = grid_from_input::<gca!(S::SLOT)>();
    grid.simply_deduce().unwrap();
    let time = grid.predicted_print_time();
    if ! S::EXAMPLE {
        println!("time expected (in μs): {time}");
    }
}
