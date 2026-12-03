use itertools::Itertools;

use crate::utils::{
    Parsable,
    grid::grid::Grid,
    points::point2d::Point2d,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Foggy Forest";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (map, points) = parse();
    let mut count = 0;

    for (i, p1) in points.iter().enumerate() {
        for p2 in &points[i + 1..] {
            if p2.y != p1.y {
                break;
            }

            let d = p2.x - p1.x;

            if p1.y + d < map.height as isize && map[(p1.x, p1.y + d)] && map[(p2.x, p2.y + d)] {
                count += 1;
            }
        }
    }

    count.solution()
}

pub fn part2() -> Option<Solution> {
    let (map, points) = parse();
    let mut count = 0;

    for (i, p1) in points.iter().enumerate() {
        for p2 in &points[i + 1..] {
            if p2.x <= p1.x {
                continue;
            }

            let d = p2 - p1;

            if p1.x >= d.y
                && p2.y + d.x < map.height as isize
                && map[(p1.x - d.y, p1.y + d.x)]
                && map[(p2.x - d.y, p2.y + d.x)]
            {
                count += 1;
            }
        }
    }

    count.solution()
}

fn parse() -> (Grid<bool>, Vec<Point2d>) {
    let mut map = Vec::new();
    let mut points = Vec::new();
    let mut y = 0;

    for line in INPUT.lines() {
        for (x, b) in line.bytes().enumerate() {
            if b == b'#' {
                map.push(true);
                points.push(Point2d::new(x as isize, y));
            } else {
                map.push(false);
            }
        }
        y += 1;
    }

    (Grid::from_vec_height(map, y as usize), points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (325 as i32).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (1252 as i32).solution());
    }
}
