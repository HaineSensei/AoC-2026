use std::ops::Index;

use crate::shared::{parse_as_usize, split_on};

pub mod a;
pub mod b;

const INPUT: [&str;2] = [
    include_str!("input.txt"),
    include_str!("input.eg.0.txt")
]
.map(str::trim_ascii);

const INPUTS: [Inputs;2] = INPUT.map(
    const |input| {
        let [seed_str,start_str,len_str] = split_on(b'\n', input);

        assert!(&seed_str[..6] == "Seed: ");
        let seed = &seed_str[6..];

        assert!(&start_str[..16] == "Password start: ");
        let start = parse_as_usize(&start_str[16..]);
        let start = unsafe {start.unwrap_unchecked()};

        assert!(&len_str[..17] == "Password length: ");
        let length = parse_as_usize(&len_str[17..]);
        let length = unsafe {length.unwrap_unchecked()};

        Inputs { seed, start, length }
    }
);

#[derive(Debug, Clone, Copy)]
struct Inputs {
    seed: &'static str,
    start: usize,
    length: usize
}

const impl Index<usize> for Inputs {
    type Output = u8;

    fn index(&self, mut index: usize) -> &Self::Output {
        if index >= self.length {
            panic!("Index out of range!");
        }
        let bytes = self.seed.as_bytes();
        let seed_len = bytes.len();
        index += self.start-1;
        while index >= seed_len {
            index = previous_idx(seed_len,index);
        }
        &bytes[index]
    }
}

const fn previous_idx(seed_len: usize, idx: usize) -> usize {
    let extension_idx = idx - seed_len;
    let (section, pos) = pairing(extension_idx);
    section+(section-pos)
}

const fn pairing(n: usize) -> (usize, usize) {
    // 0 2 5
    // 1 4
    // 3
    //
    //
    // n = section*(section + 1)/2 + pos
    // section^2 + section + 2*pos - 2*n = 0
    // section = (-1 + sqrt(1 + 8(n - pos)))/2
    // we're assuming that pos is minimal for this to be an integer, 
    // and therefore, can take the floor sqrt of 1 + 8*n in place of it.

    // note halving rounds down so even isqrt results get reduced appropriately as well.
    let section = ((1 + 8*n).isqrt() - 1) / 2;
    let pos = n - (section*(section + 1)) / 2;
    assert!(pos <= section);
    (section,pos)
}

impl Inputs {
    fn generate_password(self) -> String {
        let bytes = (0..self.length)
        .map(|idx|self[idx])
        .collect::<Vec<_>>();
        String::from_utf8_lossy_owned(bytes)
    }

    fn fixed_start(mut self) -> Self {
        self.start+=100000000000000usize;
        self
    }
}