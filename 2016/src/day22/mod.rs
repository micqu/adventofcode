use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{
    Solution, map,
    utils::{ToNumbers, grid::grid::Grid, points::point2d::Point2d, solution::IntoSolution},
};

pub const TITLE: &str = "Grid computing";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let nodes = parse();

    let is_viable =
        |i: usize, j: usize| nodes.data[i].used != 0 && nodes.data[j].avail >= nodes.data[i].used;

    let mut viable = 0;
    for i in 0..nodes.data.len() - 1 {
        for j in i + 1..nodes.data.len() {
            if is_viable(i, j) || is_viable(j, i) {
                viable += 1;
            }
        }
    }

    viable.solution()
}

pub fn part2() -> Option<Solution> {
    let nodes = parse();
    let mut simple = nodes.same_size_with('.');

    let mut blank: Option<Point2d> = None;
    for (i, n) in nodes.data.iter().enumerate() {
        if n.used == 0 {
            simple.data[i] = '-';
            blank = Some(Point2d::new(
                i as isize % simple.width as isize,
                i as isize / simple.width as isize,
            ));
        } else if n.size > 100 {
            simple.data[i] = '#';
        }
    }

    let g = Point2d::new(simple.width as isize - 1, 0);
    let steps = astar(blank?, g, &simple).unwrap() + 1;

    (steps + (g.x - 1) as usize * 5).solution()
}

// sliding puzzle
fn astar(blank: Point2d, goal: Point2d, nodes: &Grid<char>) -> Option<usize> {
    let mut seen = map!(Point2d, usize);
    let mut q = BinaryHeap::new();
    q.push(Reverse((0, 0, blank)));

    let goal_left = goal.left();

    while let Some(Reverse((_, cost, u))) = q.pop() {
        if u == goal_left {
            return Some(cost);
        }

        for (n, _) in nodes.four_connected(&u) {
            if nodes[n] != '#' && n != goal {
                let g = cost + 1;

                if seen.get(&n).is_none_or(|c| g < *c) {
                    seen.insert(n, g);

                    let h = (goal_left - n).l1();
                    q.push(Reverse((g + h, g, n)));
                }
            }
        }
    }

    None
}

fn parse() -> Grid<Node> {
    let mut nodes = Grid::from_vec_width(vec![Node::new(0, 0, 0,); 30 * 35], 30);
    let mut lines = INPUT.lines();
    lines.nth(1);

    for line in lines {
        let numbers: Vec<usize> = line.numbers();
        let node = &mut nodes[(numbers[0], numbers[1])];
        node.size = numbers[2];
        node.used = numbers[3];
        node.avail = numbers[4];
    }

    nodes
}

#[derive(Debug, Clone)]
struct Node {
    size: usize,
    used: usize,
    avail: usize,
}

impl Node {
    fn new(size: usize, used: usize, avail: usize) -> Self {
        Self { size, used, avail }
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (1043 as i32).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (185 as usize).solution());
    }
}
