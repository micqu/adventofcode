use itertools::Itertools;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Dusty Shed";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let mut set = [0usize; 3];
    let mut min = 0;
    let mut counts: Vec<u16> = vec![0; 1000];
    let mut bytes = INPUT.bytes();

    while let Some(i) = Parsable::<usize>::next_number(&mut bytes) {
        counts[i] += 1;

        if set.contains(&i) {
            min = (counts[set[1]] < counts[set[0]]) as usize
                + (counts[set[2]] < counts[set[1]]) as usize;
        } else if counts[i] > counts[set[min]] {
            set[min] = i;
            min = (counts[set[1]] < counts[set[0]]) as usize
                + (counts[set[2]] < counts[set[1]]) as usize;
        }
    }

    set.iter().product::<usize>().solution()
}

pub fn part2() -> Option<Solution> {
    let mut counts = vec![0u16; 1000];
    let mut bytes = INPUT.bytes();

    while let Some(n) = Parsable::<usize>::next_number(&mut bytes) {
        counts[n] += 1;
    }

    counts
        .iter()
        .enumerate()
        .filter(|(_, x)| **x != 0)
        .sorted_unstable_by_key(|x| *x.1)
        .take(3)
        .map(|x| x.0)
        .product::<usize>()
        .solution()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (122120325 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (134809948 as usize).solution());
    }
}
