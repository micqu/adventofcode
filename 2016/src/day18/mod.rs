use crate::{Solution, utils::solution::IntoSolution};

pub const TITLE: &str = "Like a Rogue";

pub fn part1() -> Option<Solution> {
    let input = ".^^..^...^..^^.^^^.^^^.^^^^^^.^.^^^^.^^.^^^^^^.^...^......^...^^^..^^^.....^^^^^^^^^....^^...^^^^..^";
    count_safe_tiles(input, 40).solution()
}

pub fn part2() -> Option<Solution> {
    let input = ".^^..^...^..^^.^^^.^^^.^^^^^^.^.^^^^.^^.^^^^^^.^...^......^...^^^..^^^.....^^^^^^^^^....^^...^^^^..^";
    count_safe_tiles(input, 400000).solution()
}

fn count_safe_tiles(input: &str, rows: usize) -> usize {
    let mut traps: u128 = 0;
    let mut mask: u128 = 0;

    for ch in input.chars() {
        traps = traps << 1 | (ch == '^') as u128;
        mask = mask << 1 | 1;
    }

    let mut count = 0;
    for _ in 0..rows {
        count += (mask ^ traps).count_ones() as usize;
        traps = (traps << 1 ^ traps >> 1) & mask;
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (2005 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (20008491 as usize).solution());
    }
}
