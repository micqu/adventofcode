use itertools::Itertools;

use crate::{
    Solution,
    day23::Arg::{Value, Var},
    utils::{ToNumber, solution::IntoSolution},
};

pub const TITLE: &str = "Safe Cracking";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let mut registers = [7, 0, 0, 0];
    run_assembunny(&mut registers);
    registers[0].solution()
}

pub fn part2() -> Option<Solution> {
    let mut registers = [12, 0, 0, 0];
    run_assembunny(&mut registers);
    registers[0].solution()
}

fn run_assembunny(registers: &mut [isize; 4]) {
    let mut instructions = parse().unwrap();
    let mut i: isize = 0;

    while i >= 0 && i < instructions.len() as isize {
        match instructions[i as usize] {
            Instruction::Cpy(Value(a), Var(b)) => registers[b] = a,
            Instruction::Cpy(Var(a), Var(b)) => registers[b] = registers[a],
            Instruction::Inc(Var(a)) => registers[a] += 1,
            Instruction::Dec(Var(a)) => registers[a] -= 1,
            Instruction::Jnz(a, b) => {
                let skip = match a {
                    Value(a) => a != 0,
                    Var(a) => registers[a] != 0,
                };

                let jmp = match b {
                    Value(a) => a,
                    Var(a) => registers[a],
                };

                if skip {
                    i += jmp - 1;
                }
            }
            Instruction::Tgl(Var(a)) => {
                let j = i + registers[a];
                if j >= 0 && j < instructions.len() as isize {
                    instructions[j as usize] = match instructions[j as usize] {
                        Instruction::Jnz(a, b) => Instruction::Cpy(a, b),
                        Instruction::Cpy(a, b) => Instruction::Jnz(a, b),
                        Instruction::Inc(a) => Instruction::Dec(a),
                        Instruction::Dec(a) => Instruction::Inc(a),
                        Instruction::Tgl(a) => Instruction::Inc(a),
                    };
                }
            }
            _ => {}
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

                let a = a.number().map(|v| Value(v)).or_else(|| Some(Var(ch(a))))?;
                Instruction::Cpy(a, Var(ch(b)))
            }
            "inc" => Instruction::Inc(Var(ch(second))),
            "dec" => Instruction::Dec(Var(ch(second))),
            "jnz" => {
                let Some((a, b)) = second.split_whitespace().collect_tuple() else {
                    unreachable!();
                };

                let a = a.number().map(|v| Value(v)).or_else(|| Some(Var(ch(a))))?;
                let b = b.number().map(|v| Value(v)).or_else(|| Some(Var(ch(b))))?;
                Instruction::Jnz(a, b)
            }
            "tgl" => Instruction::Tgl(Var(ch(second))),
            _ => unreachable!(),
        };

        instructions.push(instruction);
    }

    Some(instructions)
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Jnz(Arg, Arg),
    Cpy(Arg, Arg),
    Inc(Arg),
    Dec(Arg),
    Tgl(Arg),
}

#[derive(Debug, Clone, Copy)]
enum Arg {
    Value(isize),
    Var(usize),
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (10500 as isize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (479007060 as isize).solution());
    }
}
