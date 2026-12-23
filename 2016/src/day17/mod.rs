use std::{cmp::Reverse, collections::BinaryHeap};

use itertools::Itertools;
use md5::{Digest, Md5};

use crate::{
    Solution,
    utils::{grid::iterators::ADJ_FOUR_POINT2D, points::point2d::Point2d, solution::IntoSolution},
};

pub const TITLE: &str = "Two Steps Forward";

pub fn part1() -> Option<Solution> {
    let input = "edjrjqaa";
    let mut q = BinaryHeap::new();
    q.push(Reverse((0, Point2d::new(0, 0), Md5::digest(input), vec![])));

    while let Some(Reverse((cost, pos, digest, path))) = q.pop() {
        if pos.x == 3 && pos.y == 3 {
            return path.iter().join("").solution();
        }

        for ((d, dch), ch) in format!("{:x}", digest)
            .chars()
            .take(4)
            .enumerate()
            .map(|(i, ch)| (dir(i), ch))
        {
            let next_pos = pos + d;

            if next_pos.x < 0 || next_pos.x > 3 || next_pos.y < 0 || next_pos.y > 3 {
                continue;
            }

            if is_open(ch) {
                let mut next_path = path.clone();
                next_path.push(dch);
                let next_digest = Md5::digest(&format!("{}{}", input, next_path.iter().join("")));
                q.push(Reverse((cost + 1, next_pos, next_digest, next_path)));
            }
        }
    }

    None
}

pub fn part2() -> Option<Solution> {
    let input = "edjrjqaa";
    let mut q = Vec::new();
    q.push((0, Point2d::new(0, 0), Md5::digest(input), vec![]));

    let mut best = 0;
    while let Some((cost, pos, digest, path)) = q.pop() {
        if pos.x == 3 && pos.y == 3 {
            best = best.max(cost);
            continue;
        }

        for ((d, dch), ch) in format!("{:x}", digest)
            .chars()
            .take(4)
            .enumerate()
            .map(|(i, ch)| (dir(i), ch))
        {
            let next_pos = pos + d;

            if next_pos.x < 0 || next_pos.x > 3 || next_pos.y < 0 || next_pos.y > 3 {
                continue;
            }

            if is_open(ch) {
                let mut next_path = path.clone();
                next_path.push(dch);
                let next_digest = Md5::digest(&format!("{}{}", input, next_path.iter().join("")));
                q.push((cost + 1, next_pos, next_digest, next_path));
            }
        }
    }

    best.solution()
}

fn dir(dir: usize) -> (Point2d, char) {
    match dir {
        0 => (ADJ_FOUR_POINT2D[3], 'U'),
        1 => (ADJ_FOUR_POINT2D[1], 'D'),
        2 => (ADJ_FOUR_POINT2D[2], 'L'),
        3 => (ADJ_FOUR_POINT2D[0], 'R'),
        _ => unreachable!(),
    }
}

fn is_open(ch: char) -> bool {
    match ch {
        'b' | 'c' | 'd' | 'e' | 'f' => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), ("DUDRDLRRRD").solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (502_i32).solution());
    }
}
