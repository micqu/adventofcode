use crate::{
    Solution,
    utils::{grid::grid::Grid, points::point2d::Point2d},
};

pub const TITLE: &str = "Air Duct Spelunking";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (map, points, start) = parse();

    None
}

pub fn part2() -> Option<Solution> {
    None
}

fn parse() -> (Grid<bool>, Vec<Point2d>, Point2d) {
    let mut start = None;
    let mut map = Grid::empty();
    let mut points = Vec::new();
    let mut y = 0;

    for line in INPUT.lines() {
        for (x, b) in line.bytes().enumerate() {
            match b {
                b'#' => map.data.push(true),
                n if n.is_ascii_digit() => {
                    let p = Point2d::new(x as isize, y as isize);
                    if n == b'0' {
                        start = Some(p);
                    } else {
                        points.push(p);
                    }
                    map.data.push(false);
                }
                _ => map.data.push(false),
            }
        }

        y += 1;
    }

    map.set_width_from_height(y);

    (map, points, start.unwrap())
}

#[cfg(test)]
mod tests {
    use crate::utils::solution::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (0 as isize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (0 as isize).solution());
    }
}
