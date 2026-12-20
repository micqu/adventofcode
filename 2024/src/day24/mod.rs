use std::collections::HashSet;

use itertools::Itertools;

use crate::utils::solution::{IntoSolution, Solution};

pub const TITLE: &str = "Crossed Wires";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (mut wires, gates) = parse();
    simulate(&mut wires, &gates);
    read_wires(b'z', 46, &wires).solution()
}

pub fn part2() -> Option<Solution> {
    let (_, gates) = parse();
    solve(&gates).solution()
}

fn solve(gates: &Vec<Gate>) -> String {
    let mut ands = Vec::new();
    let mut xors = Vec::new();
    let mut ors = Vec::new();

    for gate in gates {
        match gate {
            Gate::And(_, _, _) => ands.push(gate),
            Gate::Xor(_, _, _) => xors.push(gate),
            Gate::Or(_, _, _) => ors.push(gate),
        }
    }

    let mut wrong_wires = HashSet::<usize>::default();

    for gate in gates {
        match gate {
            Gate::And(a, b, c) => {
                if let (b'z', _, _) = decode(*c) {
                    wrong_wires.insert(*c);
                }

                let first_x = (b'x', b'0', b'0');
                let first_y = (b'y', b'0', b'0');

                if (decode(*a) != first_x || decode(*b) != first_y)
                    && (decode(*a) != first_y || decode(*b) != first_x)
                {
                    if ors.iter().all(|o| !o.matches_any_args(*c)) {
                        wrong_wires.insert(*c);
                    }
                }
            }
            Gate::Or(_, _, _) => {}
            Gate::Xor(a, b, c) => {
                let first_letter_a = decode(*a).0;
                let first_letter_b = decode(*b).0;

                if (first_letter_a != b'x' || first_letter_b != b'y')
                    && (first_letter_a != b'y' || first_letter_b != b'x')
                {
                    let first_letter_c = decode(*c).0;
                    if first_letter_c != b'z' {
                        wrong_wires.insert(*c);
                    }
                }

                for or in &ors {
                    if or.matches_any_args(*c) {
                        wrong_wires.insert(*c);
                    }
                }
            }
        }
    }

    let get_z = |i: usize| -> usize { encode(b'z', (i as u8 / 10) + b'0', (i as u8 % 10) + b'0') };

    for i in 0..45 {
        let z = get_z(i);
        if !xors.iter().any(|x| x.output() == z) {
            wrong_wires.insert(z);
        }
    }

    let z = get_z(45);
    if !ors.iter().any(|x| x.output() == z) {
        wrong_wires.insert(z);
    }

    let mut result = Vec::new();

    for wire in &wrong_wires {
        let (a, b, c) = decode(*wire);
        result.push(format!("{}{}{}", a as char, b as char, c as char));
    }

    result.sort();
    result.join(",")
}

fn simulate(wires: &mut Vec<Option<bool>>, gates: &Vec<Gate>) {
    let mut seen = vec![false; gates.len()];
    let mut done = false;

    while !done {
        done = true;

        for (i, gate) in gates.iter().enumerate() {
            if seen[i] {
                continue;
            }

            done = false;

            match gate {
                Gate::And(a, b, c) => {
                    if let Some((a, b)) = wires[*a].zip(wires[*b]) {
                        seen[i] = true;
                        wires[*c] = Some(a & b);
                    }
                }
                Gate::Or(a, b, c) => {
                    if let Some((a, b)) = wires[*a].zip(wires[*b]) {
                        seen[i] = true;
                        wires[*c] = Some(a | b);
                    }
                }
                Gate::Xor(a, b, c) => {
                    if let Some((a, b)) = wires[*a].zip(wires[*b]) {
                        seen[i] = true;
                        wires[*c] = Some(a ^ b);
                    }
                }
            }
        }
    }
}

fn read_wires(ch: u8, len: usize, wires: &Vec<Option<bool>>) -> usize {
    let mut output: usize = 0;

    for i in (0..len).rev() {
        let b = (i / 10 % 10) as u8;
        let c = (i % 10) as u8;

        if wires[encode(ch, b + 48, c + 48)].unwrap() {
            output = output << 1 | 1;
        } else {
            output <<= 1;
        }
    }

    output
}

fn parse() -> (Vec<Option<bool>>, Vec<Gate>) {
    let mut wires = vec![None; 36 * 36 * 36];
    let mut gates = Vec::new();
    let mut lines = INPUT.lines();

    while let Some(line) = lines.next() {
        if line.is_empty() {
            break;
        }

        let mut line = line.bytes();
        let wire = next_wire(&mut line);
        let value = (line.skip(2).next().unwrap() - b'0') != 0;
        wires[wire] = Some(value);
    }

    while let Some(line) = lines.next() {
        let mut split = line.split(' ');

        let a = next_wire(&mut split.next().unwrap().bytes());
        let gate = split.next().unwrap();
        let b = next_wire(&mut split.next().unwrap().bytes());
        let output = next_wire(&mut split.skip(1).next().unwrap().bytes());

        gates.push(match gate {
            "AND" => Gate::And(a, b, output),
            "OR" => Gate::Or(a, b, output),
            "XOR" => Gate::Xor(a, b, output),
            _ => unreachable!(),
        });
    }

    (wires, gates)
}

fn next_wire<T: Iterator<Item = u8>>(iter: &mut T) -> usize {
    let (Some(a), Some(b), Some(c)) = (iter.next(), iter.next(), iter.next()) else {
        unreachable!();
    };

    return encode_byte(a) * 36 * 36 + encode_byte(b) * 36 + encode_byte(c);
}

fn encode(a: u8, b: u8, c: u8) -> usize {
    encode_byte(a) * 36 * 36 + encode_byte(b) * 36 + encode_byte(c)
}

fn decode(a: usize) -> (u8, u8, u8) {
    (
        decode_byte(a / 36 / 36),
        decode_byte((a / 36) % 36),
        decode_byte(a % 36),
    )
}

fn encode_byte(a: u8) -> usize {
    if a >= 97 {
        (a - b'a') as usize
    } else {
        (a - b'0') as usize + 26
    }
}

fn decode_byte(a: usize) -> u8 {
    if a >= 26 {
        a as u8 + b'0' - 26
    } else {
        a as u8 + b'a'
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Gate {
    And(usize, usize, usize),
    Xor(usize, usize, usize),
    Or(usize, usize, usize),
}

impl Gate {
    fn matches_any_args(&self, a: usize) -> bool {
        match self {
            Gate::And(x, y, _) => *x == a || *y == a,
            Gate::Xor(x, y, _) => *x == a || *y == a,
            Gate::Or(x, y, _) => *x == a || *y == a,
        }
    }

    fn output(&self) -> usize {
        match self {
            Gate::And(_, _, c) => *c,
            Gate::Xor(_, _, c) => *c,
            Gate::Or(_, _, c) => *c,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (36035961805936 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(
            super::part2(),
            ("jqf,mdd,skh,wpd,wts,z11,z19,z37").solution()
        );
    }
}
