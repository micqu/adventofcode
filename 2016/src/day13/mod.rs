use std::collections::VecDeque;

use crate::{
    Solution,
    utils::{Parsable, grid::grid::Grid, points::point2d::Point2d, solution::IntoSolution},
};

pub const TITLE: &str = "A Maze of Twisty Little Cubicles";

// wrong 88
pub fn part1() -> Option<Solution> {
    let maze = generate_maze(1362, 50, 50);
    let start = Point2d::new(1, 1);
    let goal = Point2d::new(31, 39);
    let mut costs = maze.same_size_with(usize::MAX);

    bfs(&start, &goal, &mut costs, &maze)?.solution()
}

pub fn part2() -> Option<Solution> {
    let maze = generate_maze(1362, 60, 60);
    let start = Point2d::new(1, 1);
    let mut visited = maze.same_size_with(false);
    bfs_count(&start, &mut visited, &maze).solution()
}

fn bfs(start: &Point2d, goal: &Point2d, costs: &mut Grid<usize>, m: &Grid<bool>) -> Option<usize> {
    let mut q = VecDeque::new();
    q.push_back((*start, 0));
    costs[start] = 0;

    while let Some((u, cost)) = q.pop_front() {
        if u == *goal {
            return Some(cost);
        }

        for (n, _) in m.four_connected(&u) {
            if !m[n] && cost + 1 < costs[n] {
                costs[n] = cost + 1;
                q.push_back((n, cost + 1));
            }
        }
    }

    None
}

fn bfs_count(start: &Point2d, visited: &mut Grid<bool>, m: &Grid<bool>) -> usize {
    let mut q = VecDeque::new();
    q.push_back((*start, 0));
    visited[start] = true;

    let mut count = 0;
    while let Some((u, cost)) = q.pop_front() {
        if cost <= 50 {
            count += 1;
        } else {
            continue;
        }

        for (n, _) in m.four_connected(&u) {
            if !m[n] && !visited[n] && cost + 1 <= 50 {
                visited[n] = true;
                q.push_back((n, cost + 1));
            }
        }
    }

    count
}

fn generate_maze(favorite_number: usize, w: usize, h: usize) -> Grid<bool> {
    let f = |x: usize, y: usize| x * x + 3 * x + 2 * x * y + y + y * y + favorite_number;
    let mut maze = Grid::from_vec_width(vec![false; h * w], w);

    for j in 0..h {
        for i in 0..w {
            if f(i, j).count_ones() % 2 == 1 {
                maze[(i, j)] = true;
            }
        }
    }

    maze
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (82 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (138 as isize).solution());
    }
}
