use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let password = INPUTS[S::SLOT].fixed_start().generate_password();
    if S::EXAMPLE {
        if S::SLOT == 1 {
            assert_eq!(&password,"edebcaac")
        }
    } else {
        println!("fixed password: {password}");
    }
}

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>();
    }
}
