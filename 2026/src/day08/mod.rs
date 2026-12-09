use itertools::Itertools;
use num::Integer;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Word Pass";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (seed, start, len) = parse();

    (start..start + len)
        .map(|x| solve(&seed, x - 1))
        .join("")
        .solution()
}

pub fn part2() -> Option<Solution> {
    let (seed, mut start, len) = parse();
    start += 100000000000000;

    (start..start + len)
        .map(|x| solve(&seed, x - 1))
        .join("")
        .solution()
}

fn solve(seed: &Vec<char>, mut p: usize) -> char {
    while p >= seed.len() {
        p -= seed.len();
        let n = (8 * p + 1).isqrt().div_ceil(2);
        let s = n * (n - 1) / 2;
        p = 2 * (n - 1) - (p - s);
    }

    return seed[p];
}

fn parse() -> (Vec<char>, usize, usize) {
    let mut seed = Vec::new();
    let mut bytes = INPUT.bytes().skip(6);

    while let Some(b) = bytes.next()
        && b != b'\n'
    {
        seed.push(b as char);
    }

    (
        seed,
        bytes.next_number().unwrap(),
        bytes.next_number().unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), ("vgqwghpqwmbhpqvq").solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), ("mbqpqvgmbhpwqvgm").solution());
    }
}
