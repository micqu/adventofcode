use std::collections::btree_map::Entry;

use fxhash::FxHashMap;
use itertools::Itertools;
use num::Integer;
use num::integer::gcd;

use crate::utils::NextNumbers;
use crate::utils::Parsable;
use crate::utils::grid::grid::*;
use crate::utils::grid::iterators::*;
use crate::utils::points::point2d::*;
use crate::utils::solution::*;

pub const TITLE: &str = "Lava Flows";
const INPUT: &'static str = include_str!("input.txt");
type Id = usize;

pub fn part1() -> Option<Solution> {
    let shovel = next_id(&mut "SHOVEL".bytes());
    let instructions = parse();
    let r = solve(shovel, &instructions).unwrap();
    format!("{},{}", r.x, r.y).solution()
}

pub fn part2() -> Option<Solution> {
    let (shovel, x, b1, b2) = (1000, 1001, 1002, 1003);
    let instructions = parse2(shovel, x);

    let mut pivots: Vec<Option<(usize, usize)>> = vec![None; 1002];
    let mut terms = Vec::new();

    for i in instructions {
        let mut row = match i {
            Instruction::At(a, p) => vec![(a, 1), (b1, p.x), (b2, p.y)],
            Instruction::From(a, p, b) => vec![(a, 1), (b, -1), (b1, p.x), (b2, p.y)],
            Instruction::Between(a, b, c) => vec![(a, 2), (b, -1), (c, -1)],
        };

        row.sort_unstable();

        while let Some((from, to)) = row.first().and_then(|t| pivots[t.0]) {
            row = eliminate(&row, &terms[from..to]);
        }

        if let Some(&t) = row.first() {
            let start = terms.len();
            terms.append(&mut row);
            pivots[t.0] = Some((start, terms.len()));
        }
    }

    let (start, end) = pivots[x].unwrap();
    let [(_, c), (_, x), (_, y)] = terms[start..end] else {
        panic!()
    };

    format!("{},{}", x / c, y / c).solution()
}

fn eliminate(row: &Vec<(usize, isize)>, pivots: &[(usize, isize)]) -> Vec<(usize, isize)> {
    let mut rr = Vec::new();
    let (mut i, mut j) = (1, 1);
    let gcd = row[0].1.gcd(&pivots[0].1);
    let (a, b) = (pivots[0].1 / gcd, row[0].1 / gcd);

    while let (Some(&(r_idx, r_coeff)), Some(&(p_idx, p_coeff))) = (row.get(i), pivots.get(j)) {
        match r_idx.cmp(&p_idx) {
            std::cmp::Ordering::Less => {
                rr.push((r_idx, a * r_coeff));
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                rr.push((p_idx, -b * p_coeff));
                j += 1;
            }
            std::cmp::Ordering::Equal => {
                let new_coeff = a * r_coeff - b * p_coeff;
                if new_coeff != 0 {
                    rr.push((r_idx, new_coeff));
                }
                i += 1;
                j += 1;
            }
        }
    }

    rr.extend(row[i..].iter().map(|x| (x.0, a * x.1)));
    rr.extend(pivots[j..].iter().map(|x| (x.0, -b * x.1)));
    rr
}

fn parse2(shovel: usize, x: usize) -> Vec<Instruction> {
    let mut instructions = Vec::<Instruction>::new();
    let mut ids = FxHashMap::<usize, usize>::default();
    ids.insert(next_id(&mut "SHOVEL".bytes()), shovel);
    ids.insert(next_id(&mut "X".bytes()), x);

    let mut map_id = |id| {
        let next_id = ids.len();
        *ids.entry(id).or_insert(next_id)
    };

    for line in INPUT.lines() {
        let mut bytes = line.bytes();
        let id = map_id(next_id(&mut bytes));

        let instruction = match bytes.nth(3).unwrap() {
            n if n == b'-' || n == b'+' => {
                let x = Parsable::<isize>::next_number(&mut bytes).unwrap()
                    * if n == b'-' { -1 } else { 1 };
                let y = bytes.next_number().unwrap();
                Instruction::From(id, Point2d::new(x, y), map_id(next_id(&mut bytes.skip(5))))
            }
            b'a' => {
                bytes.nth(1);
                let x = bytes.next_number().unwrap();
                let y = bytes.next_number().unwrap();
                Instruction::At(id, Point2d::new(x, y))
            }
            b'b' => {
                bytes.nth(6);
                let a = map_id(next_id(&mut bytes));
                let b = map_id(next_id(&mut bytes.skip(4)));
                Instruction::Between(id, a, b)
            }
            _ => panic!(),
        };

        instructions.push(instruction);
    }

    instructions
}

fn next_id<I>(bytes: &mut I) -> Id
where
    I: Iterator<Item = u8>,
{
    let mut i: Id = 0;

    while let Some(b) = bytes.next()
        && b != b' '
        && b != b'\n'
    {
        i = i * 26 + (b - b'A') as Id;
    }

    i
}

#[derive(Debug, Eq, Ord, PartialEq, Hash, Copy, Clone, PartialOrd)]
enum Instruction {
    At(Id, Point2d),
    From(Id, Point2d, Id),
    Between(Id, Id, Id),
}

fn solve(id: Id, g: &FxHashMap<Id, Vec<Instruction>>) -> Option<Point2d> {
    for location in &g[&id] {
        match location {
            Instruction::At(_, p) => return Some(*p),
            Instruction::From(_, d, b) => {
                if let Some(a) = solve(*b, g) {
                    return Some(d + a);
                }
            }
            Instruction::Between(_, b, c) => {
                if let (Some(b), Some(c)) = (solve(*b, g), solve(*c, g)) {
                    return Some((b + c) / 2);
                }
            }
        }
    }

    None
}

fn parse() -> FxHashMap<Id, Vec<Instruction>> {
    let mut instructions = FxHashMap::<Id, Vec<Instruction>>::default();

    for line in INPUT.lines() {
        let mut bytes = line.bytes();
        let id = next_id(&mut bytes);

        let instruction = match bytes.nth(3).unwrap() {
            n if n == b'-' || n == b'+' => {
                let x = Parsable::<isize>::next_number(&mut bytes).unwrap()
                    * if n == b'-' { -1 } else { 1 };
                let y = bytes.next_number().unwrap();
                Instruction::From(id, Point2d::new(x, y), next_id(&mut bytes.skip(5)))
            }
            b'a' => {
                bytes.nth(1);
                let x = bytes.next_number().unwrap();
                let y = bytes.next_number().unwrap();
                Instruction::At(id, Point2d::new(x, y))
            }
            b'b' => {
                bytes.nth(6);
                let a = next_id(&mut bytes);
                let b = next_id(&mut bytes.skip(4));
                Instruction::Between(id, a, b)
            }
            _ => panic!(),
        };

        instructions
            .entry(id)
            .or_insert(Vec::new())
            .push(instruction);
    }

    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), ("19379,10762").solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), ("17818,10125").solution());
    }
}
