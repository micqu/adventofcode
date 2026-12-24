use itertools::Itertools;

use crate::{Solution, utils::solution::IntoSolution};

pub const TITLE: &str = "Scrambled Letters and Hash";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let mut input = "abcdefgh".chars().collect_vec();

    for operation in parse()? {
        operation.apply(&mut input);
    }

    input.iter().join("").solution()
}

pub fn part2() -> Option<Solution> {
    let mut input = "fbgdceah".chars().collect_vec();

    for operation in parse()?.iter().rev() {
        operation.invert(&mut input);
    }

    input.iter().join("").solution()
}

fn parse() -> Option<Vec<Operation>> {
    let mut operations = Vec::new();

    for line in INPUT.lines() {
        let Some((first, second, remaining)) = line.splitn(3, ' ').collect_tuple() else {
            unreachable!();
        };

        let mut chars = remaining.bytes();
        let (a, b) = (chars.next()?, chars.last()?);

        let operation = match first {
            "swap" => match second {
                "position" => Operation::SwapPos((a - b'0') as usize, (b - b'0') as usize),
                "letter" => Operation::SwapLetter(a as char, b as char),
                _ => unreachable!(),
            },
            "rotate" => match second {
                "left" => Operation::RotLeft((a - b'0') as usize),
                "right" => Operation::RotRight((a - b'0') as usize),
                "based" => Operation::RotFromPos(b as char),
                _ => unreachable!(),
            },
            "reverse" => Operation::Reverse((a - b'0') as usize, (b - b'0') as usize),
            "move" => Operation::Move((a - b'0') as usize, (b - b'0') as usize),
            _ => unreachable!(),
        };

        operations.push(operation);
    }

    Some(operations)
}

#[derive(Debug)]
enum Operation {
    SwapPos(usize, usize),
    SwapLetter(char, char),
    RotLeft(usize),
    RotRight(usize),
    RotFromPos(char),
    Reverse(usize, usize),
    Move(usize, usize),
}

impl Operation {
    fn apply(&self, input: &mut Vec<char>) {
        match self {
            Operation::SwapPos(a, b) => input.swap(*a, *b),
            Operation::SwapLetter(a, b) => {
                let mut pos = [0, 0];
                let mut found = 0;
                let mut i = 0;

                while found < 2 {
                    if input[i] == *a || input[i] == *b {
                        pos[found] = i;
                        found += 1;
                    }

                    i += 1;
                }

                input.swap(pos[0], pos[1]);
            }
            Operation::RotLeft(a) => input.rotate_left(*a),
            Operation::RotRight(a) => input.rotate_right(*a),
            Operation::RotFromPos(a) => {
                let pos = input.iter().position(|x| x == a).unwrap();
                let shift = 1 + if pos >= 4 { pos + 1 } else { pos };
                let len = input.len();
                input.rotate_right(shift % len);
            }
            Operation::Reverse(a, b) => input[*a..=*b].reverse(),
            Operation::Move(a, b) => {
                let ch = input.remove(*a);
                input.insert(*b, ch);
            }
        }
    }

    fn invert(&self, input: &mut Vec<char>) {
        match self {
            Operation::RotLeft(a) => input.rotate_right(*a),
            Operation::RotRight(a) => input.rotate_left(*a),
            Operation::RotFromPos(a) => {
                let pos = input.iter().position(|x| x == a).unwrap();
                let len = input.len();
                let mut curr = pos;

                loop {
                    input.rotate_left(1);
                    curr = (curr + len - 1) % len;
                    let shift = 1 + if curr >= 4 { curr + 1 } else { curr };

                    if (curr + shift) % len == pos {
                        break;
                    }
                }
            }
            Operation::Move(a, b) => {
                let ch = input.remove(*b);
                input.insert(*a, ch);
            }
            o => o.apply(input),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), ("cbeghdaf").solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), ("bacdefgh").solution());
    }
}
