use core::panic;

use itertools::Itertools;

use crate::utils::grid::grid::*;
use crate::utils::grid::iterators::*;
use crate::utils::points::point2d::*;
use crate::utils::solution::*;

pub const TITLE: &str = "Peaceful Parlor";
const INPUT: &'static str = include_str!("input.txt");
type Segment = [PointDir; 2];

pub fn part1() -> Option<Solution> {
    let (mut m, mut q) = parse();
    solve(&mut q, &mut m);
    time(&m).solution()
}

pub fn part2() -> Option<Solution> {
    let (mut m, mut q) = parse();
    let mut segments = Vec::new();

    loop {
        q = solve(&mut q, &mut m);

        if q.len() == 0 {
            break;
        }

        segments.clear();
        let mut seen = m.same_size_with(false);

        for n in m.positions_point2d() {
            if m[n] != '#' && m[n] != '.' && !seen[n] {
                if let Some(segment) = get_segment(&n, &m, &mut seen) {
                    segments.push(segment);
                }
            }
        }

        solve2(&segments, &mut m);
    }

    time(&m).solution()
}

fn solve(q: &mut Vec<Point2d>, m: &mut Grid<char>) -> Vec<Point2d> {
    let mut points = Vec::new();

    while let Some(u) = q.pop() {
        if let Some(ch) = find_ch(&u, &m) {
            m[u] = ch;

            for (n, _) in m.four_connected(&u) {
                if m[n] == '.' {
                    q.push(n);
                }
            }
        } else {
            points.push(u);
        }
    }

    points
}

fn solve2(segments: &Vec<Segment>, m: &mut Grid<char>) -> bool {
    let mut found = false;

    for seg in segments {
        for i in 0..2 {
            let end = seg[i];
            let other = seg[(i + 1) % 2];

            if let Some(ch) = find_possible_ch(&end, &other, m) {
                m[end.pos] = ch;
                found = true;
            }
        }
    }

    found
}

fn get_segment(p: &Point2d, m: &Grid<char>, seen: &mut Grid<bool>) -> Option<Segment> {
    let mut segment = [None; 2];
    let mut j = 0;

    for d in 0..4 {
        if dir(m[p]) & 1 << d != 0 {
            segment[j] = get_segment_end(p, (d + 2) % 4, m, seen);
            j += 1;
        }
    }

    let Some((a, b)) = segment[0].zip(segment[1]) else {
        return None;
    };

    Some([a, b])
}

fn get_segment_end(
    p: &Point2d,
    mut dir: usize,
    m: &Grid<char>,
    seen: &mut Grid<bool>,
) -> Option<PointDir> {
    let mut c = *p;

    loop {
        if m[c] == '.' {
            return Some(PointDir { pos: c, dir });
        }

        seen[c] = true;

        dir = next_dir(dir, m[c]);
        c += ADJ_FOUR_POINT2D[dir];

        if c == *p {
            return None;
        }
    }
}

fn next_dir(d: usize, c: char) -> usize {
    for i in 0..4 {
        if dir(c) & 1 << i != 0 && i != (d + 2) % 4 {
            return i;
        }
    }

    panic!()
}

fn find_ch(u: &Point2d, m: &Grid<char>) -> Option<char> {
    let (mut connected, mut free) = (0usize, 0usize);

    for (n, d) in m.four_connected(&u) {
        if m[n] == '.' {
            free |= 1 << d;
        } else if m[n] != '#' && dir(m[n]) & (1 << (d + 2) % 4) != 0 {
            connected |= 1 << d;
        }
    }

    match (connected.count_ones(), free.count_ones()) {
        (2, _) => Some(ch(connected)),
        (1, 1) => Some(ch(connected | free)),
        (0, 2) => Some(ch(free)),
        _ => None,
    }
}

fn find_possible_ch(end: &PointDir, other: &PointDir, m: &Grid<char>) -> Option<char> {
    let mut illegal = 0;
    let mut legal_dir = 0;

    for d in [(end.dir), (end.dir + 3) % 4, (end.dir + 1) % 4] {
        let n = end.pos + ADJ_FOUR_POINT2D[d];

        if !m.contains(&n)
            || n == other.pos
            || m[n] == '#'
            || (m[n] != '.' && 1 << (d + 2) % 4 & dir(m[n]) == 0)
        {
            illegal += 1;
            continue;
        }

        legal_dir = d;
    }

    if illegal == 2 {
        return Some(ch(1 << (end.dir + 2) % 4 | 1 << legal_dir));
    }

    None
}

fn dir(c: char) -> usize {
    match c {
        'F' => 0b0011,
        '7' => 0b0110,
        'J' => 0b1100,
        'L' => 0b1001,
        '|' => 0b1010,
        '-' => 0b0101,
        _ => panic!(),
    }
}

fn ch(d: usize) -> char {
    match d {
        0b0011 => 'F',
        0b0110 => '7',
        0b1100 => 'J',
        0b1001 => 'L',
        0b1010 => '|',
        0b0101 => '-',
        _ => panic!(),
    }
}

fn time(m: &Grid<char>) -> usize {
    let mut time: usize = 0;

    for p in m.positions_point2d() {
        time += match m[p] {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        } * (1 + p.y as usize + p.x as usize * 1000);
    }

    time
}

#[derive(Debug, Clone, Copy)]
struct PointDir {
    pos: Point2d,
    dir: usize,
}

fn parse() -> (Grid<char>, Vec<Point2d>) {
    let mut dots = Vec::new();
    let mut m = Vec::new();
    let mut y = 0;

    for line in INPUT.lines() {
        for (x, b) in line.chars().enumerate() {
            if b == '.' {
                dots.push(Point2d::new(x as isize, y as isize));
            }
            m.push(b);
        }

        y += 1;
    }

    (Grid::from_vec_height(m, y), dots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (7942478303 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (8743376654 as usize).solution());
    }
}
