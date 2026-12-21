use crate::{
    Solution,
    utils::{Parsable, solution::IntoSolution},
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
    let instructions = parse();
    let mut i: isize = 0;

    while let Some(instruction) = instructions.get(i as usize) {
        match instruction {
            Instruction::CpyVal(a, b) => registers[*b] = *a,
            Instruction::Cpy(a, b) => registers[*b] = registers[*a],
            Instruction::Inc(a) => registers[*a] += 1,
            Instruction::Dec(a) => registers[*a] -= 1,
            Instruction::JnzVal(a, b) => {
                if *a != 0 {
                    i += b;
                    i -= 1;
                }
            }
            Instruction::Jnz(a, b) => {
                if registers[*a] != 0 {
                    i += b;
                    i -= 1;
                }
            }
        }

        i += 1;
    }
}

fn parse() -> Vec<Instruction> {
    let mut instructions = Vec::new();
    let mut lines = INPUT.lines();

    while let Some(line) = lines.next() {
        let mut split = line.split_whitespace();

        let instruction = match split.next() {
            Some("cpy") => {
                let next = split.next().unwrap();
                let var = (split.next().unwrap().bytes().next().unwrap() - b'a') as usize;

                if next.chars().next().unwrap().is_ascii_digit() {
                    Instruction::CpyVal(next.bytes().next_number().unwrap(), var)
                } else {
                    Instruction::Cpy((next.bytes().next().unwrap() - b'a') as usize, var)
                }
            }
            Some("inc") => {
                let var = (split.next().unwrap().bytes().next().unwrap() - b'a') as usize;
                Instruction::Inc(var)
            }
            Some("dec") => {
                let var = (split.next().unwrap().bytes().next().unwrap() - b'a') as usize;
                Instruction::Dec(var)
            }
            Some("jnz") => {
                let next = split.next().unwrap();
                let jmp = split.next().unwrap().bytes().next_number().unwrap();

                if next.chars().next().unwrap().is_ascii_digit() {
                    Instruction::JnzVal(next.bytes().next_number().unwrap(), jmp)
                } else {
                    Instruction::Jnz((next.bytes().next().unwrap() - b'a') as usize, jmp)
                }
            }
            _ => unreachable!(),
        };

        instructions.push(instruction);
    }

    instructions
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
