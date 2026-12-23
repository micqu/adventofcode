use std::mem::swap;

use itertools::Itertools;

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
    let mut input = input.chars().collect_vec();
    let mut tmp = vec!['.'; input.len()];

    let mut count = input.iter().filter(|c| **c == '.').count();

    for _ in 1..rows as isize {
        for x in 0..input.len() as isize {
            let prev = [-1, 0, 1].map(|d| {
                if x + d >= 0 && x + d < input.len() as isize {
                    return input.get((x + d) as usize);
                }

                None
            });

            let is_trap = match prev {
                [Some('^'), Some('^'), c] if c != Some(&'^') => true,
                [a, Some('^'), Some('^')] if a != Some(&'^') => true,
                [Some('^'), b, c] if b != Some(&'^') && c != Some(&'^') => true,
                [a, b, Some('^')] if a != Some(&'^') && b != Some(&'^') => true,
                _ => false,
            };

            if is_trap {
                tmp[x as usize] = '^';
            } else {
                tmp[x as usize] = '.';
                count += 1;
            };
        }

        swap(&mut input, &mut tmp);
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
