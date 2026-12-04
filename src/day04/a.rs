use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let total = {
        INPUT[S::SLOT]
        .lines()
        .map(str::parse::<Code>)
        .map(|x|x.expect("failed to parse"))
        .map(|code|PartialCodeWithRepeat::create_min_freeest(&code).repeat)
        .sum::<usize>()
    };
    if S::EXAMPLE {
        if S::SLOT == 1 {
            assert_eq!(total, 16)
        }
    } else {
        println!("total: {total}");
    }
}

#[cfg(test)]
mod example_tests {
    use super::*;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
    }

    const TEST_CODES: [&str;6] = {
        let mut out =  ["";6];
        let mut idx = 0;
        let mut start_idx = 0;
        let input = INPUT[1];
        let input_len = input.len();
        let input = input.as_bytes();
        let mut out_idx = 0;
        while idx < input_len {
            if input[idx] == b'\n' {
                out[out_idx] = input[start_idx..idx].as_ascii().unwrap().as_str();
                start_idx = idx+1;
                out_idx += 1;
            }
            idx += 1;
        }
        out[5] = input[start_idx..input_len].as_ascii().unwrap().as_str();
        out
    };

    #[test]
    fn test_codes_parse() {
        assert_eq!(TEST_CODES.map(str::len), [10, 3, 8, 8, 8, 3])
    }

    #[test]
    fn eg_0_0() {
        let code: Code = TEST_CODES[0].parse().unwrap();
        assert_eq!(PartialCodeWithRepeat::create_min_freeest(&code).repeat, 3)
    }

    #[test]
    fn eg_0_1() {
        let code: Code = TEST_CODES[1].parse().unwrap();
        assert_eq!(PartialCodeWithRepeat::create_min_freeest(&code).repeat, 2)
    }

    #[test]
    fn eg_0_2() {
        let code: Code = TEST_CODES[2].parse().unwrap();
        assert_eq!(PartialCodeWithRepeat::create_min_freeest(&code).repeat, 5)
    }

    #[test]
    fn eg_0_3() {
        let code: Code = TEST_CODES[3].parse().unwrap();
        assert_eq!(PartialCodeWithRepeat::create_min_freeest(&code).repeat, 4)
    }

    #[test]
    fn eg_0_4() {
        let code: Code = TEST_CODES[4].parse().unwrap();
        assert_eq!(PartialCodeWithRepeat::create_min_freeest(&code).repeat, 1)
    }

    #[test]
    fn eg_0_5() {
        let code: Code = TEST_CODES[5].parse().unwrap();
        assert_eq!(PartialCodeWithRepeat::create_min_freeest(&code).repeat, 1)
    }
}