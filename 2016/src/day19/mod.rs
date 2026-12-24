use itertools::Itertools;

use crate::{Solution, utils::solution::IntoSolution};

pub const TITLE: &str = "An Elephant Named Joseph";

pub fn part1() -> Option<Solution> {
    let n: usize = 3001330;
    let elf = (n & !(1 << n.highest_one()?)) << 1 | 1;
    elf.solution()
}

pub fn part2() -> Option<Solution> {
    let n: usize = 3001330;

    let mut i = 1;
    while i * 3 < n {
        i *= 3;
    }

    (n - i).solution()
}

fn f(n: usize) -> usize {
    let mut elves = (1..=n).collect_vec();

    let mut i = 0;
    while elves.len() > 1 {
        let j = (i + elves.len() / 2) % elves.len();
        elves.remove(j);

        if j > i {
            i = (i + 1) % elves.len();
        }
    }

    elves[0]
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (1808357 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (1407007 as usize).solution());
    }
}
