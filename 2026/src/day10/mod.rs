use std::collections::BinaryHeap;

use fxhash::{FxHashMap, hash};
use itertools::Itertools;

use crate::utils::{
    grid::{grid::Grid, iterators::ADJ_FOUR_POINT2D},
    points::point2d::Point2d,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Icy Expanse";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (regions, robots, _) = parse();
    let mut instructions = 1;

    for (region, robots) in regions.iter().zip(robots) {
        let mut seen = region.same_size_with(false);

        instructions *= robots
            .iter()
            .fold(0, |acc, r| acc + solve(*r, 0, &region, &mut seen).unwrap());
    }

    instructions.solution()
}

pub fn part2() -> Option<Solution> {
    let (regions, robots, goals) = parse();
    let mut instructions = 1;
    let mut seen = FxHashMap::<usize, usize>::default();
    let mut i = 0;

    while let (Some(region), Some(robots), Some(goals)) =
        (regions.get(i), robots.get(i), goals.get(i))
    {
        let mut costs = region.same_size_with(usize::MAX);
        for g in goals {
            calc_costs(*g, 0, &region, &mut costs);
        }

        seen.clear();
        instructions *= solve2(robots.clone(), &costs, hash(goals), region, &mut seen).unwrap();
        i += 1;
    }

    instructions.solution()
}

fn solve(c: Point2d, instructions: usize, m: &Grid<char>, seen: &mut Grid<bool>) -> Option<usize> {
    if m[c] == 'S' {
        return Some(instructions);
    }

    seen[c] = true;
    let mut min = None;

    for (n, _) in m.four_connected(&c) {
        if m[n] != '#' && !seen[n] {
            if let Some(s) = solve(n, instructions + 1, m, seen) {
                min = (min.or(Some(s))).min(Some(s));
            }
        }
    }

    min
}

fn calc_costs(c: Point2d, cost: usize, m: &Grid<char>, costs: &mut Grid<usize>) {
    if cost < costs[c] {
        costs[c] = cost;
    } else {
        return;
    }

    for (n, _) in m.four_connected(&c) {
        if m[n] != '#' {
            calc_costs(n, cost + 1, m, costs);
        }
    }
}

fn solve2(
    robots: Vec<Point2d>,
    costs: &Grid<usize>,
    goal: usize,
    m: &Grid<char>,
    seen: &mut FxHashMap<usize, usize>,
) -> Option<usize> {
    let heuristic =
        |state: &Vec<Point2d>| -> usize { state.iter().map(|x| costs[x]).max().unwrap() };

    seen.insert(hash(&robots), 0);

    let mut q = BinaryHeap::<State>::new();
    q.push(State {
        instructions: 0,
        cost: 0,
        robots: robots,
    });

    while let Some(u) = q.pop() {
        let key = hash(&u.robots);

        if u.instructions > *seen.get(&key).unwrap_or(&usize::MAX) {
            continue;
        }

        if key == goal {
            return Some(u.instructions);
        }

        for d in ADJ_FOUR_POINT2D {
            let mut moved = false;
            let mut next = u.robots.clone();

            for r in &mut next {
                if m[*r + d] != '#' {
                    *r += d;
                    moved = true;
                }
            }

            if moved {
                let g = u.instructions + 1;
                let key = hash(&next);

                if seen.get(&key).is_none_or(|c| g < *c) {
                    seen.insert(key, g);
                    q.push(State {
                        instructions: g,
                        cost: g + heuristic(&next),
                        robots: next,
                    });
                }
            }
        }
    }

    None
}

#[derive(Eq, PartialEq)]
struct State {
    cost: usize,
    instructions: usize,
    robots: Vec<Point2d>,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.instructions.cmp(&other.instructions))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn parse() -> (Vec<Grid<char>>, Vec<Vec<Point2d>>, Vec<Vec<Point2d>>) {
    let mut regions = vec![Grid::empty()];
    let mut robots = vec![Vec::new()];
    let mut goals = vec![Vec::new()];
    let (mut y, mut i) = (0, 0);

    for line in INPUT.lines() {
        if line.is_empty() {
            regions[i].set_width_from_height(y);
            regions.push(Grid::empty());
            robots.push(Vec::new());
            goals.push(Vec::new());
            (y, i) = (0, i + 1);
        } else {
            for (x, c) in line.chars().enumerate() {
                regions[i].data.push(c);

                if c == '@' {
                    robots[i].push(Point2d::new(x as isize, y as isize));
                } else if c == 'S' {
                    goals[i].push(Point2d::new(x as isize, y as isize));
                }
            }

            y += 1;
        }
    }

    regions[i].set_width_from_height(y);
    (regions, robots, goals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (37021630464 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (677055600 as usize).solution());
    }
}
