use std::{array::from_fn, str::FromStr};

use crate::shared::count_appearances_in;

pub mod a;
pub mod b;

const INPUT: [&str;2] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt")
]
.map(str::trim_ascii);

const RULE_STRS: [&[&str];2] = [
    &split_on::<{count_appearances_in(b' ',INPUT[0]) + 1}>(b' ', INPUT[0]),
    &split_on::<{count_appearances_in(b' ',INPUT[1]) + 1}>(b' ', INPUT[1])
];

const RULES: [&[Rule];2] = [
    from_fn::<Rule,{RULE_STRS[0].len()},_>(const |idx| unsafe {Rule::from_str(RULE_STRS[0][idx]).unwrap_unchecked()}).as_slice(),
    from_fn::<Rule,{RULE_STRS[1].len()},_>(const |idx| unsafe {Rule::from_str(RULE_STRS[1][idx]).unwrap_unchecked()}).as_slice(),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Display(usize);

impl Display {
    const fn new() -> Self {
        Display(0)
    }

    fn apply(self, rule: Rule) -> Self {
        let x = match rule {
            Append(digit) => format!("{}{}",self.0,digit.0).parse().unwrap(),
            Multiply(num) => self.0*num,
            Divide(num) => self.0/num,
            Replace { start, end } => {
                format!("{}",self.0)
                .chars()
                .map(Digit::from)
                .map(Result::unwrap)
                .map(|digit| if digit == start {
                    end
                } else {
                    digit
                })
                .map(Digit::to_usize)
                .map(|x|x.to_string())
                .collect::<String>()
                .parse()
                .unwrap()
            },
            Octal => format!("{:o}",self.0).parse().unwrap(),
            Backspace => {
                let string = format!("{}",self.0);
                let len = string.len();
                if len == 1 {
                    0
                } else {
                    string[..len-1].parse().unwrap()
                }
            },
            Identity => self.0
        };

        // only appears in part 2, but not relevant to part 1 by the authors' construction of the input.
        if x < 10000 {
            Display(x)
        } else {
            self
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Digit(char);

impl Digit {
    const fn from(x: char) -> Result<Self, &'static str> {
        if is_digit(x) {
            Ok(Self(x))
        } else {
            Err("Invalid digit")
        }
    }

    const fn to_usize(self) -> usize {
        match self.0 {
            '0' => 0,
            '1' => 1,
            '2' => 2,
            '3' => 3,
            '4' => 4,
            '5' => 5,
            '6' => 6,
            '7' => 7,
            '8' => 8,
            '9' => 9,
            _ => unreachable!()
        }
    }
}

const fn is_digit(c: char) -> bool {
    match c {
        '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' => true,
        _ => false
    }
} 

const DIGIT_STR: &str = "0123456789";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rule {
    Append(Digit),
    Multiply(usize),
    Divide(usize),
    Replace{
        start: Digit,
        end: Digit
    },
    Octal,
    Backspace,
    Identity
}
use Rule::*;

use crate::shared::split_on;

const impl FromStr for Rule {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            [b'[',d,b']'] => if let Ok(digit) = Digit::from(*d as char) {
                Ok(Append(digit))
            } else {
                Err("Could not parse digit in Append rule")
            },
            [b'[',b'*',..] => if let Ok(num) = parse_as_usize(&s[2..s.len()-1]) && match s.as_bytes().last() {Some(b']') => true, _ => false } {
                Ok(Multiply(num))
            } else {
                Err("Could not parse number in Multiply rule")
            },
            [b'[',b'/',..] => if let Ok(num) = parse_as_usize(&s[2..s.len()-1]) && match s.as_bytes().last() {Some(b']') => true, _ => false } {
                Ok(Divide(num))
            } else {
                Err("Could not parse number in Divide rule")
            },
            [b'[',d1,b'-',b'>',d2,b']'] => if let Ok(start) = Digit::from(*d1 as char) {
                if let Ok(end) = Digit::from(*d2 as char) {
                    Ok(Replace { start, end })
                } else {
                    Err("Could not parse second digit in Replace rule")
                }
            } else {
                Err("Could not parse first digit in Replace rule")
            },
            [b'[',b'o',b'c',b't',b']'] => Ok(Octal),
            [b'[',b'b',b'k',b's',b'p',b']'] => Ok(Backspace),
            _ => Err("Could not parse as a rule")
        }
    }
}

const fn parse_as_usize(s: &str) -> Result<usize,&'static str> {
    let mut idx = 0;
    let mut out = 0;
    while idx < s.len() {
        out *= 10;
        out+= Digit::from(s.as_bytes()[idx] as char)?.to_usize();
        idx += 1;
    }
    Ok(out)
}

#[cfg(test)]
mod parse_tests {
    use super::*;

    #[test]
    fn test_parse_rules() {
        assert_eq!(
            RULES[1],
            &[
                Append(Digit::from('9').unwrap()),
                Multiply(9),
                Divide(2),
                Replace { 
                    start: Digit::from('1').unwrap(),
                    end: Digit::from('9').unwrap()
                },
                Octal,
                Backspace
            ]
        )
    }
}

#[cfg(test)]
mod logic_tests {
    use super::*;

    #[test]
    fn test_apply() {
        let start_value = Display::new();
        assert_eq!(start_value.0,0);

        let after_append = start_value.apply(Append(Digit::from('9').unwrap()));
        assert_eq!(after_append.0,9);

        let after_mult = after_append.apply(Multiply(9));
        assert_eq!(after_mult.0,81);

        let after_replace = after_mult.apply(
            Replace { 
                    start: Digit::from('1').unwrap(),
                    end: Digit::from('9').unwrap()
                }
        );
        assert_eq!(after_replace.0,89);
    }
}