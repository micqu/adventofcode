use itertools::Itertools;
use num::BigUint;

use crate::{Solution, utils::solution::IntoSolution};

pub const TITLE: &str = "Dragon Checksum";

pub fn part1() -> Option<Solution> {
    let len = 272;
    let n = fill(0b11011110011011101 as usize, len);
    let (checksum, len) = checksum(n, len);

    (format!("{checksum:>0len$b}")).solution()
}

pub fn part2() -> Option<Solution> {
    let len = 35651584;
    let n = fill(0b11011110011011101 as usize, len);
    let (checksum, len) = checksum(n, len);

    (format!("{checksum:>0len$b}")).solution()
}

fn checksum(mut n: BigUint, mut len: usize) -> (BigUint, usize) {
    while len % 2 == 0 {
        let next_len = len / 2;
        let mut next_n = BigUint::ZERO;
        let mut i = 0;

        for mut chunk in &(0..len).rev().chunks(2) {
            let (Some(a), Some(b)) = (chunk.next(), chunk.next()) else {
                unreachable!();
            };

            let bit = n.bit(a as u64) ^ n.bit(b as u64);
            next_n.set_bit((next_len - 1 - i) as u64, !bit);

            i += 1;
        }

        len = next_len;
        n = next_n;
    }

    (n, len)
}

fn fill(initial: usize, len: usize) -> BigUint {
    let mut curr_len = initial.bit_width() as usize;
    let mut n = BigUint::from(initial);

    while curr_len < len {
        n <<= curr_len + 1;

        for i in 0..curr_len {
            let from = curr_len * 2 - i;
            n.set_bit(i as u64, !n.bit(from as u64));
        }

        curr_len = curr_len * 2 + 1;
    }

    n >> (curr_len - len)
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), ("00000100100001100").solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), ("00011010100010010").solution());
    }
}
