use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let code = code::<S>();
    let repeat_len = PartialCodeWithRepeat::create_min_freeest(&code).repeat;
    if S::EXAMPLE {
        if S::SLOT == 2 {
            assert_eq!(repeat_len, 16)
        }
    } else {
        println!("repeat length: {repeat_len}");
    }
}

fn code<S: InputSource>() -> Code {
    INPUT[S::SLOT]
    .lines()
    .map(str::chars)
    .flatten()
    .collect::<String>()
    .parse()
    .unwrap()
}

#[cfg(test)]
mod example_tests {
    use super::*;
    use crate::shared::Example;

    #[test]
    fn eg_1_result() {
        solve::<Example<1>>()
    }

    #[test]
    fn eg_1_value() {
        let code = code::<Example<1>>();
        let example_code_start: Code = include_str!("input.eg.1.help.txt").parse().unwrap();
        let example_code = PartialCodeWithRepeat {
            len: code.len,
            repeat: example_code_start.len,
            data: example_code_start.data,
        };
        let example_code_expansion = example_code.to_code();
        assert!(code.matches(&example_code_expansion));
        let min_freeest_code = PartialCodeWithRepeat::create_min_freeest(&code);
        let min_freeest_code_expansion = min_freeest_code.to_code();
        assert!(min_freeest_code_expansion.matches(&code));
        assert!(min_freeest_code_expansion.matches(&example_code_expansion));
    }
}