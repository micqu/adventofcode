use itertools::Itertools;
use std::collections::VecDeque;

use crate::utils::{
    Parsable,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Rhythmic Factory";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let instructions = parse();
    let mut numbers = [false; 1000];
    let mut q = VecDeque::new();
    q.push_back((0, 0));

    while let Some((i, u)) = q.pop_front() {
        if i == 3 {
            continue;
        }

        for inst in &instructions {
            let n = apply_instruction(u, inst);
            if !numbers[n] {
                numbers[n] = true;
                q.push_back((i + 1, n));
            }
        }
    }

    numbers
        .iter()
        .enumerate()
        .filter(|x| *x.1)
        .map(|x| x.0)
        .sum::<usize>()
        .solution()
}

pub fn part2() -> Option<Solution> {
    let instructions = parse();
    let mut numbers = [false; 10000];
    let mut q = vec![0];

    while let Some(u) = q.pop() {
        for inst in &instructions {
            let n = apply_instruction(u, inst);
            if n < 10000 && !numbers[n] {
                numbers[n] = true;
                q.push(n);
            }
        }
    }

    numbers
        .iter()
        .enumerate()
        .filter(|x| *x.1)
        .map(|x| x.0)
        .sum::<usize>()
        .solution()
}

fn apply_instruction(s: usize, inst: &Instruction) -> usize {
    match inst {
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
    let mut insts = Vec::new();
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
