use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let grid = grid_from_input::<gca!(S::SLOT)>();
    // deduce recurses ~465 levels deep on the real input at ~57.6 KiB a level
    // (about 26.3 MiB), past the default 8 MiB main-thread stack, so give it its own.
    let solved_grid = std::thread::scope(|s|
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn_scoped(s, || grid.deduced().unwrap())
            .unwrap()
            .join()
            .unwrap()
    );
    let time = solved_grid.predicted_print_time();
    if ! S::EXAMPLE {
        println!("full print time (in μs): {time}");
    }
}
