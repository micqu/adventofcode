use fxhash::FxHashMap;
use itertools::Itertools;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Perilous Pier";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    INPUT
        .lines()
        .fold(0, |acc, barcode| solve(&barcode.as_bytes()) + acc)
        .solution()
}

pub fn part2() -> Option<Solution> {
    let input = INPUT.replace('\n', "");
    solve(&input.as_bytes()).solution()
}

fn solve(barcode: &[u8]) -> usize {
    'outer: for len in 1..barcode.len() {
        for i in 0..len {
            if !barcode
                .iter()
                .skip(i)
                .step_by(len)
                .filter(|x| **x != b'?')
                .all_equal()
            {
                continue 'outer;
            }
        }

        return len;
    }

    barcode.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (7973 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (1919 as usize).solution());
    }
}
