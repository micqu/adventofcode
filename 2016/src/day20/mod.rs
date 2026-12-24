use std::ops::RangeInclusive;

use crate::{
    Solution,
    utils::{Parsable, solution::IntoSolution},
};

pub const TITLE: &str = "Firewall Rules";
const INPUT: &'static str = include_str!("input.txt");
type Range = RangeInclusive<usize>;

pub fn part1() -> Option<Solution> {
    let mut ranges = parse();

    merge(&mut ranges);

    for i in 0..ranges.len() - 1 {
        if ranges[i].end() + 1 < *ranges[i + 1].start() {
            return (ranges[i].end() + 1).solution();
        }
    }

    unreachable!()
}

pub fn part2() -> Option<Solution> {
    let mut ranges = parse();
    merge(&mut ranges);

    let allowed = (0..=4294967295_usize).count();
    let mut blacklisted = 0;

    for r in ranges {
        blacklisted += r.count();
    }

    (allowed - blacklisted).solution()
}

fn merge(ranges: &mut Vec<Range>) {
    ranges.sort_unstable_by(|a, b| a.start().cmp(b.start()));

    let mut i = 0;

    while i < ranges.len() - 1 {
        let a = &ranges[i];
        let b = &ranges[i + 1];

        if a.end() + 1 >= *b.start() {
            let end = a.end().max(b.end());
            ranges[i] = *a.start()..=*end;
            ranges.remove(i + 1);
        } else {
            i += 1;
        }
    }
}

fn parse() -> Vec<Range> {
    let mut ranges: Vec<Range> = Vec::new();

    for line in INPUT.lines() {
        let mut bytes = line.bytes();
        ranges.push(bytes.next_number().unwrap()..=bytes.next_number().unwrap());
    }

    ranges
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (4793564 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (146 as usize).solution());
    }
}
