use itertools::Itertools;

use crate::{
    Solution,
    utils::{ToNumber, solution::IntoSolution},
};

pub const TITLE: &str = "Leonardo's Monorail";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let mut registers = [0; 4];
    run_assembunny(&mut registers);
    registers[0].solution()
}

pub fn part2() -> Option<Solution> {
    let mut registers = [0, 0, 1, 0];
    run_assembunny(&mut registers);
    registers[0].solution()
}

fn run_assembunny(registers: &mut [isize; 4]) {
    let instructions = parse().unwrap();
    let mut i: isize = 0;

    while let Some(instruction) = instructions.get(i as usize) {
        match instruction {
            Instruction::CpyVal(a, b) => registers[*b] = *a,
            Instruction::Cpy(a, b) => registers[*b] = registers[*a],
            Instruction::Inc(a) => registers[*a] += 1,
            Instruction::Dec(a) => registers[*a] -= 1,
            Instruction::JnzVal(a, b) => {
                if *a != 0 {
                    i = i + b - 1;
                }
            }
            Instruction::Jnz(a, b) => {
                if registers[*a] != 0 {
                    i = i + b - 1;
                }
            }
        }

        i += 1;
    }
}

fn parse() -> Option<Vec<Instruction>> {
    let mut instructions = Vec::new();
    let mut lines = INPUT.lines();

    let ch = |s: &str| -> usize { (s.bytes().next().unwrap() - b'a') as usize };

    while let Some(line) = lines.next() {
        let Some((first, second)) = line.splitn(2, ' ').collect_tuple() else {
            unreachable!();
        };

        let instruction = match first {
            "cpy" => {
                let Some((a, b)) = second.split_whitespace().collect_tuple() else {
                    unreachable!();
                };

                if let Some(n) = a.number() {
                    Instruction::CpyVal(n, ch(b))
                } else {
                    Instruction::Cpy(ch(a), ch(b))
                }
            }
            "inc" => Instruction::Inc(ch(second)),
            "dec" => Instruction::Dec(ch(second)),
            "jnz" => {
                let Some((a, b)) = second.split_whitespace().collect_tuple() else {
                    unreachable!();
                };

                if let Some(n) = a.number() {
                    Instruction::JnzVal(n, b.number()?)
                } else {
                    Instruction::Jnz(ch(a), b.number()?)
                }
            }
            _ => unreachable!(),
        };

        instructions.push(instruction);
    }

    Some(instructions)
}

#[derive(Debug)]
enum Instruction {
    CpyVal(isize, usize),
    Cpy(usize, usize),
    Inc(usize),
    Dec(usize),
    JnzVal(usize, isize),
    Jnz(usize, isize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (318117 as isize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (9227771 as isize).solution());
    }
}
