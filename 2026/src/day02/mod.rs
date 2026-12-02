use itertools::Itertools;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Fulminating Farmland";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let mut current = 0;
    let mut bytes = INPUT.bytes();

    while let Some(n) = bytes.next() {
        current += dist(current % 6, map_instruction(n));
    }

    current.solution()
}

pub fn part2() -> Option<Solution> {
    // let mut counts = vec![0; 6];
    // let mut bytes = INPUT.bytes();

    // while let Some(n) = bytes.next() {
    //     counts[map_instruction(n)] += 1;
    // }

    // let mut current = 0;
    // for target in [0, 5, 4, 3, 2, 1] {
    //     current += dist(current % 6, target) + 6 * (counts[target] - 1);
    // }

    // current.solution()

    (INPUT.len() * 6 - 5).solution()
}

fn map_instruction(n: u8) -> usize {
    match n {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}

// Equivalent but slower: (b + 5 - a % 6) % 6 + 1
fn dist(a: usize, mut b: usize) -> usize {
    if b <= a {
        b += 6;
    }

    b - a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (3270 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (5431 as usize).solution());
    }
}
