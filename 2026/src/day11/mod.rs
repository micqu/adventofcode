use core::panic;
use std::ops::RangeInclusive;

use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Sprawling Warehouse";
const INPUT: &'static str = include_str!("input.txt");
type Range = RangeInclusive<isize>;

pub fn part1() -> Option<Solution> {
    let instructions = parse();

    let mut n = 2026;
    for inst in instructions {
        n = inst.apply(n);
    }

    n.solution()
}

pub fn part2() -> Option<Solution> {
    let instructions = parse();

    let mut n = vec![2026..=2026];
    for inst in instructions.iter().rev() {
        n = inst.invert(&n);
    }

    n.iter()
        .map(|x| x.end() - x.start() + 1)
        .sum::<isize>()
        .solution()
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
    op: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn new(op: Operation, condition: Option<Condition>) -> Self {
        Self { op, condition }
    }

    fn apply(&self, n: isize) -> isize {
        if let Some(condition) = self.condition {
            if !condition.satisfied_by(n) {
                return n;
            }
        }

        self.op.apply(n)
    }

    fn invert(&self, n: &Vec<Range>) -> Vec<Range> {
        let mut next = Vec::new();

        for after in n {
            let before = self.op.invert(after);

            if let Some(c) = self.condition {
                match c {
                    Condition::Lesser(v) => {
                        if let Some(d) = intersect(&before, &(isize::MIN..=v - 1)) {
                            next.push(d);
                        }

                        if let Some(d) = intersect(&after, &(v..=isize::MAX)) {
                            next.push(d);
                        }
                    }
                    Condition::Greater(v) => {
                        if let Some(d) = intersect(&before, &(v + 1..=isize::MAX)) {
                            next.push(d);
                        }

                        if let Some(d) = intersect(&after, &(isize::MIN..=v)) {
                            next.push(d);
                        }
                    }
                }
            } else {
                next.push(before);
            }
        }

        merge(next)
    }
}

fn intersect(a: &Range, b: &Range) -> Option<Range> {
    let min = a.start().max(b.start());
    let max = a.end().min(b.end());
    (min <= max).then(|| *min..=*max)
}

fn merge(mut next: Vec<Range>) -> Vec<Range> {
    next.sort_unstable_by_key(|x| *x.start());

    let mut ranges = Vec::new();
    for n in next {
        if let Some(last) = ranges.last_mut()
            && let Some(merged) = merge_range(last, &n)
        {
            *last = merged;
        } else {
            ranges.push(n);
        }
    }

    ranges
}

fn merge_range(a: &Range, b: &Range) -> Option<Range> {
    if *a.end() + 1 >= *b.start() {
        return Some(*a.start()..=*a.end().max(b.end()));
    }

    None
}

#[derive(Debug, Copy, Clone)]
enum Operation {
    Add(isize),
    Subtract(isize),
}

impl Operation {
    fn apply(&self, n: isize) -> isize {
        match self {
            Operation::Add(v) => n + v,
            Operation::Subtract(v) => v - n,
        }
    }

    fn invert(&self, n: &Range) -> Range {
        match self {
            Operation::Add(v) => (n.start() - v)..=(n.end() - v),
            Operation::Subtract(v) => (v - n.end())..=(v - n.start()),
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Condition {
    Lesser(isize),
    Greater(isize),
}

impl Condition {
    fn satisfied_by(&self, n: isize) -> bool {
        match self {
            Condition::Lesser(v) => n < *v,
            Condition::Greater(v) => n > *v,
        }
    }
}

fn parse() -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for line in INPUT.lines() {
        let tokens = line.split(" ").collect_vec();
        let a: Option<isize> = tokens[2].bytes().next_number();
        let b: Option<isize> = tokens[4].bytes().next_number();

        let mut condition: Option<Condition> = None;
        if tokens.len() > 5 {
            let n = tokens[8].bytes().next_number().unwrap();
            if tokens[7] == ">" {
                condition = Some(Condition::Greater(n));
            } else {
                condition = Some(Condition::Lesser(n));
            }
        }

        if let Some(a) = a {
            instructions.push(Instruction::new(Operation::Subtract(a), condition));
        } else {
            instructions.push(Instruction::new(Operation::Add(b.unwrap()), condition));
        }
    }

    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (11308179 as isize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (195379483428990 as isize).solution());
    }
}
