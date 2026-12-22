use num::Integer;

use crate::{
    Solution,
    utils::{ToNumbers, solution::IntoSolution},
};

pub const TITLE: &str = "Timing is Everything";
const INPUT: &'static str = include_str!("input.txt");
// too high 13435200
// too high  4557687
// 440895?
// wrong 60
pub fn part1() -> Option<Solution> {
    let discs = parse();
    let mut lcm = 1;
    let mut t = 0;

    for (i, (positions, start)) in discs.iter().enumerate() {
        while (start + t + i as isize + 1) % positions != 0 {
            t += lcm;
        }

        lcm = lcm.lcm(&positions);
    }

    t.solution()
}

pub fn part2() -> Option<Solution> {
    let mut discs = parse();
    discs.push((11, 0));

    let mut lcm = 1;
    let mut t = 0;

    for (i, (positions, start)) in discs.iter().enumerate() {
        while (start + t + i as isize + 1) % positions != 0 {
            t += lcm;
        }

        lcm = lcm.lcm(&positions);
    }

    t.solution()
}

fn parse() -> Vec<(isize, isize)> {
    let mut discs = Vec::new();

    for line in INPUT.lines() {
        let numbers = line.numbers();
        discs.push((numbers[1], numbers[3]));
    }

    discs
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (16106 as i32).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (22423 as i32).solution());
    }
}
