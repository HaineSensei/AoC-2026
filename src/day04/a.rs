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
const TEST_CODES: [&str;6] = {
    use crate::shared::split_on;
    split_on(b'\n', INPUT[1])
};

#[cfg(test)]
mod parse_tests {
    use super::TEST_CODES;

    #[test]
    fn test_codes_eg_01() {
        assert_eq!(TEST_CODES.map(str::len), [10, 3, 8, 8, 8, 3])
    }
}

#[cfg(test)]
mod example_tests {
    use super::*;
    use crate::shared::{Example};

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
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