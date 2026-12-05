use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Rhythmic Factory";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let insts = parse();
    let mut numbers = FxHashSet::<usize>::default();

    for i in &insts {
        for j in &insts {
            for k in &insts {
                let s = [i, j, k]
                    .iter()
                    .fold(0, |acc, inst| apply_instruction(acc, inst));

                if s > 0 {
                    numbers.insert(s);
                }
            }
        }
    }

    numbers.iter().sum::<usize>().solution()
}

pub fn part2() -> Option<Solution> {
    let instructions = parse();
    let mut seen = FxHashMap::<(usize, Instruction), usize>::default();

    solve(0, &mut seen, &instructions);

    seen.values().unique().sum::<usize>().solution()
}

fn solve(s: usize, seen: &mut FxHashMap<(usize, Instruction), usize>, insts: &Vec<Instruction>) {
    for i in insts {
        let n = apply_instruction(s, i);

        if n < 10000 {
            if seen.contains_key(&(s, *i)) {
                return;
            }

            seen.insert((s, *i), n);
            solve(n, seen, insts);
        }
    }
}

fn apply_instruction(s: usize, inst: &Instruction) -> usize {
    match inst {
        Instruction::Nop => s,
        Instruction::Append(n) => s * 10 + n,
        Instruction::Mul(n) => s * n,
        Instruction::Div(n) => s / n,
        Instruction::Replace(a, b) => replace(s, *a, *b),
        Instruction::Oct => to_oct(s),
        Instruction::Backspace => s / 10,
    }
}

fn replace(mut s: usize, a: usize, b: usize) -> usize {
    if s == a {
        return b;
    }

    let (mut t, mut i) = (0, 0);
    while s > 0 {
        t += if s % 10 == a { b } else { s % 10 } * 10usize.pow(i);
        s /= 10;
        i += 1;
    }
    t
}

fn to_oct(mut s: usize) -> usize {
    let (mut t, mut i) = (0, 0);
    while s > 0 {
        t += (s & 0b111) * 10usize.pow(i);
        s >>= 3;
        i += 1;
    }
    t
}

fn parse() -> Vec<Instruction> {
    let mut insts = vec![Instruction::Nop];
    let mut bytes = INPUT.bytes();

    while let Some(byte) = bytes.next() {
        match byte {
            b'*' => insts.push(Instruction::Mul((bytes.next().unwrap() - b'0') as usize)),
            b'/' => insts.push(Instruction::Div((bytes.next().unwrap() - b'0') as usize)),
            b'o' => insts.push(Instruction::Oct),
            b'b' => insts.push(Instruction::Backspace),
            n if n.is_ascii_digit() => {
                let a = (n - b'0') as usize;

                if let Some(b'-') = bytes.next() {
                    let b = (bytes.nth(1).unwrap() - b'0') as usize;
                    insts.push(Instruction::Replace(a, b));
                } else {
                    insts.push(Instruction::Append(a));
                }
            }
            _ => {}
        }
    }

    insts
}

#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq)]
enum Instruction {
    Nop,
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (26902 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (42615836 as usize).solution());
    }
}
