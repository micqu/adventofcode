use fxhash::FxHashSet;
use itertools::Itertools;

use crate::utils::{
    NextNumbers, Parsable,
    points::point2d::Point2d,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Obscured Airfield";
const INPUT: &'static str = include_str!("input.txt");
type Light = (usize, Vec<usize>);

pub fn part1() -> Option<Solution> {
    let g = parse();

    let c: &Light = g.iter().filter(|x| x.1.len() == 2).next().unwrap();
    let leg: &Light = &g[*c.1.first().unwrap()];
    let d1 = traverse(c, &leg, &g);
    let d2 = traverse(d1[d1.len() / 2], d1[d1.len() / 2 - 1], &g);

    d2[d2.len() / 2].0.solution()
}

pub fn part2() -> Option<Solution> {
    let g = parse();

    let c: &Light = g.iter().filter(|x| x.1.len() == 2).next().unwrap();
    let leg: &Light = &g[*c.1.first().unwrap()];
    let edge = traverse(c, &leg, &g);

    let mut relative_pos = [Point2d::new(0, 0); 4];

    for (dx, &a) in edge.iter().enumerate() {
        let leg = if dx == 0 { edge[1] } else { edge[dx - 1] };

        for (dy, &b) in traverse(a, leg, &g).iter().enumerate() {
            match b.0 {
                2026 => {
                    relative_pos[0].x = dx as isize;
                    relative_pos[0].y = dy as isize;
                }
                n if n > 0 && n < 4 => {
                    relative_pos[n].x = dx as isize;
                    relative_pos[n].y = dy as isize;
                }
                _ => {}
            };
        }
    }

    let fixed_lights = [
        Point2d::new(47, 30),
        Point2d::new(29, 59),
        Point2d::new(56, 35),
    ];

    for sign in [
        Point2d::new(1, 1),
        Point2d::new(1, -1),
        Point2d::new(-1, 1),
        Point2d::new(-1, -1),
    ] {
        for swap in [false, true] {
            let mut d1 = relative_pos[2] - relative_pos[1];
            let mut d2 = relative_pos[3] - relative_pos[1];

            if swap {
                d1.swap();
                d2.swap();
            }

            if fixed_lights[0] + d1 * sign == fixed_lights[1]
                && fixed_lights[0] + d2 * sign == fixed_lights[2]
            {
                let mut d0 = relative_pos[0] - relative_pos[1];

                if swap {
                    d0.swap();
                }

                let r = fixed_lights[0] + d0 * sign;
                return format!("{0},{1}", r.x, r.y).solution();
            }
        }
    }

    None
}

fn traverse<'a>(mut c: &'a Light, mut leg: &'a Light, g: &'a Vec<Light>) -> Vec<&'a Light> {
    let mut path = vec![c];

    'outer: loop {
        for &next in c.1.iter() {
            if next == leg.0 || path.iter().rev().take(2).any(|x| next == x.0) {
                continue;
            }

            if let Some(shared) = get_shared_node(&g[next], &leg, &path) {
                c = &g[next];
                leg = &g[shared];
                path.push(c);
                continue 'outer;
            }
        }

        break;
    }

    path
}

fn get_shared_node(a: &Light, b: &Light, seen: &Vec<&Light>) -> Option<usize> {
    for &i in &a.1 {
        for &j in &b.1 {
            if i == j && seen.iter().rev().take(2).all(|x| i != x.0) {
                return Some(i);
            }
        }
    }
    None
}

fn parse() -> Vec<Light> {
    let mut g: Vec<Light> = vec![(0, Vec::new()); 3000];

    for line in INPUT.lines() {
        let mut bytes = line.bytes();
        let from: usize = bytes.next_number().unwrap();
        for n in bytes.next_numbers() {
            g[from].0 = from;
            g[from].1.push(n);
            g[n].0 = n;
            g[n].1.push(from);
        }
    }

    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (1360 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), ("46,37").solution());
    }
}
