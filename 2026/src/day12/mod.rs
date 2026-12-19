use itertools::Itertools;

use crate::utils::{
    grid::{grid::Grid, iterators::ADJ_FOUR_POINT2D},
    points::point2d::Point2d,
    solution::{IntoSolution, Solution},
};

pub const TITLE: &str = "Unfathomable Workshop";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (recursive, mundane) = parse();
    let costs = compute_costs(&mundane, &recursive, 9);
    costs[9]['T' as usize][2][0].unwrap().solution()

    // let mut cache = FxHashMap::<State, Option<usize>>::default();
    // let room = rooms['T' as usize].as_ref().unwrap();
    // let a = PointDir::new(room.get_directional_pos(2), 2);
    // let b = PointDir::new(room.get_directional_pos(0), 0);
    // let state = State::new(9, 'T', a, b, 0);
    // solve(&state, &rooms, &mut cache).unwrap().solution()
}

pub fn part2() -> Option<Solution> {
    None
}

type Room = [[Option<usize>; 4]; 4];
type CostsTable = Vec<[Room; 256]>;

fn compute_costs(
    mundane: &[Option<Grid<char>>],
    recursive: &[Option<Grid<char>>],
    max_depth: usize,
) -> CostsTable {
    let mut costs = vec![[Room::default(); 256]; max_depth + 1];

    let pos = |grid: &Grid<char>, dir: usize| match dir {
        0 => Point2d::new(grid.width as isize - 1, grid.height as isize / 2),
        1 => Point2d::new(grid.width as isize / 2, grid.height as isize - 1),
        2 => Point2d::new(0, grid.height as isize / 2),
        3 => Point2d::new(grid.width as isize / 2, 0),
        _ => panic!(),
    };

    for (r, room_opt) in mundane.iter().enumerate() {
        let Some(room) = room_opt else { continue };

        for from in 0..4 {
            let start = pos(room, from);

            for to in 0..4 {
                if from == to {
                    continue;
                }

                if from > to {
                    costs[0][r][from][to] = costs[0][r][to][from];
                    continue;
                }

                let seen = &mut room.same_size_with(false);
                costs[0][r][from][to] = dfs_mundane(start, pos(room, to), 0, room, seen);
            }
        }
    }

    for d in 1..=max_depth {
        for (r, room_opt) in recursive.iter().enumerate() {
            let Some(room) = room_opt else { continue };

            for from in 0..4 {
                let mut q = vec![(pos(room, from), from, 0)];

                while let Some((curr, dir, cost)) = q.pop() {
                    for to in 0..4 {
                        if to == dir {
                            continue;
                        }

                        let Some(sub_cost) = costs[d - 1][room[curr] as usize][dir][to] else {
                            continue;
                        };

                        if let Some(n) = room.move_dir(&curr, to, 1) {
                            q.push((n, (to + 2) % 4, cost + sub_cost + 1));
                        } else {
                            costs[d][r][from][to] = Some(cost + sub_cost);
                        };
                    }
                }
            }
        }
    }

    costs
}

fn dfs_mundane(
    a: Point2d,
    b: Point2d,
    cost: usize,
    m: &Grid<char>,
    seen: &mut Grid<bool>,
) -> Option<usize> {
    if a == b {
        return Some(cost);
    }

    seen[a] = true;
    let mut min = None;

    for (n, _) in m.four_connected(&a) {
        if m[n] != '#' && !seen[n] {
            if let Some(c) = dfs_mundane(n, b, cost + 1, m, seen) {
                min = (min.or(Some(c))).min(Some(c));
            }
        }
    }

    min
}

fn parse() -> (Vec<Option<Grid<char>>>, Vec<Option<Grid<char>>>) {
    let mut recursive = vec![None; 256];
    let mut mundane = vec![None; 256];

    let mut lines = INPUT.lines();
    while let Some(line) = lines.next() {
        if let Some(name) = line.chars().skip(6).take(1).next() {
            lines.next();

            recursive[name as usize] = Some(parse_grid(&mut lines));
            mundane[name as usize] = Some(parse_grid(&mut lines));
            lines.next();
        }
    }

    (recursive, mundane)
}

fn parse_grid<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Grid<char> {
    let mut room = Grid::empty();
    let mut y = 0;

    while let Some(line) = lines.next() {
        if !line.is_empty() {
            room.data.append(&mut line.chars().collect_vec());
            y += 1;
        } else {
            break;
        }
    }

    room.set_width_from_height(y);
    room
}

// fn solve_cached(
//     state: &State,
//     rooms: &Vec<Option<Room>>,
//     cache: &mut FxHashMap<State, Option<usize>>,
// ) -> Option<usize> {
//     if cache.contains_key(state) {
//         return cache[state];
//     }

//     let result = solve(state, rooms, cache);
//     *cache.entry(*state).or_insert(result)
// }

// fn solve(
//     state: &State,
//     rooms: &Vec<Option<Room>>,
//     cache: &mut FxHashMap<State, Option<usize>>,
// ) -> Option<usize> {
//     let room = rooms[state.name as usize].as_ref().unwrap();

//     if state.depth == 0 {
//         let mut seen = room.mundane.same_size_with(false);
//         return dfs_mundane(
//             state.current.pos,
//             state.target.pos,
//             0,
//             &room.mundane,
//             &mut seen,
//         );
//     }

//     let mut costs = room.recursive.same_size_with([usize::MAX; 4]);
//     costs[state.current.pos][state.current.dir] = 0;

//     let mut q = vec![*state];

//     while let Some(u) = q.pop() {
//         if u.current == u.target {
//             return Some(u.cost);
//         }

//         let sub_room = rooms[room.recursive[u.current.pos] as usize]
//             .as_ref()
//             .unwrap();

//         for to in 0..4 {
//             if to == u.current.dir {
//                 continue;
//             }

//             let a = PointDir::new(sub_room.get_directional_pos(u.current.dir), u.current.dir);
//             let b = PointDir::new(sub_room.get_directional_pos(to), to);
//             let next = State::new(u.depth - 1, sub_room.name, a, b, 0);

//             if let Some(sub_cost) = solve_cached(&next, rooms, cache) {
//                 let next = if let Some(n) = room.recursive.move_dir(&u.current.pos, to, 1) {
//                     let a = PointDir::new(n, (to + 2) % 4);
//                     State::new(u.depth, room.name, a, u.target, u.cost + sub_cost + 1)
//                 } else {
//                     let a = PointDir::new(u.current.pos, to);
//                     State::new(u.depth, room.name, a, u.target, u.cost + sub_cost)
//                 };

//                 let cost = &mut costs[next.current.pos][next.current.dir];
//                 if next.cost >= *cost {
//                     continue;
//                 }

//                 *cost = next.cost;
//                 q.push(next);
//             }
//         }
//     }

//     None
// }

// #[derive(Debug, Eq, Copy, Clone, PartialEq, Ord, PartialOrd, Hash)]
// struct PointDir {
//     pos: Point2d,
//     dir: usize,
// }

// impl PointDir {
//     fn new(pos: Point2d, dir: usize) -> Self {
//         Self { pos, dir }
//     }
// }

// #[derive(Debug, Eq, Copy, Clone)]
// struct State {
//     depth: usize,
//     name: char,
//     current: PointDir,
//     target: PointDir,
//     cost: usize,
// }

// impl State {
//     fn new(depth: usize, name: char, current: PointDir, target: PointDir, cost: usize) -> Self {
//         Self {
//             depth,
//             name,
//             current,
//             target,
//             cost,
//         }
//     }
// }

// impl Hash for State {
//     fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
//         self.depth.hash(state);
//         self.name.hash(state);
//         self.current.hash(state);
//         self.target.hash(state);
//     }
// }

// impl PartialEq for State {
//     fn eq(&self, other: &Self) -> bool {
//         self.depth == other.depth
//             && self.name == other.name
//             && self.current == other.current
//             && self.target == other.target
//     }
// }

// #[derive(Debug, Clone)]
// struct Room {
//     name: char,
//     recursive: Grid<char>,
//     mundane: Grid<char>,
// }

// impl Room {
//     fn new(name: char) -> Self {
//         Self {
//             name,
//             recursive: Grid::empty(),
//             mundane: Grid::empty(),
//         }
//     }

//     fn get_directional_pos(&self, dir: usize) -> Point2d {
//         match dir {
//             0 => Point2d::new(
//                 self.mundane.width as isize - 1,
//                 self.mundane.height as isize / 2,
//             ),
//             1 => Point2d::new(
//                 self.mundane.width as isize / 2,
//                 self.mundane.height as isize - 1,
//             ),
//             2 => Point2d::new(0, self.mundane.height as isize / 2),
//             3 => Point2d::new(self.mundane.width as isize / 2, 0),
//             _ => panic!("Invalid direction"),
//         }
//     }

//     fn parse<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Option<Self> {
//         if let Some(line) = lines.next() {
//             if let Some(name) = line.chars().skip(6).take(1).next() {
//                 lines.next();

//                 let room = Self {
//                     name: name,
//                     recursive: Self::parse_room(lines),
//                     mundane: Self::parse_room(lines),
//                 };

//                 return Some(room);
//             }
//         }

//         None
//     }

//     fn parse_room<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Grid<char> {
//         let mut room = Grid::empty();
//         let mut y = 0;

//         while let Some(line) = lines.next() {
//             if !line.is_empty() {
//                 room.data.append(&mut line.chars().collect_vec());
//                 y += 1;
//             } else {
//                 break;
//             }
//         }

//         room.set_width_from_height(y);
//         room
//     }
// }

// fn parse() -> Vec<Option<Room>> {
//     let mut rooms = vec![None; 256];
//     let mut lines = INPUT.lines();

//     while let Some(room) = Room::parse(&mut lines) {
//         let idx = room.name as usize;
//         rooms[idx] = Some(room);
//         lines.next();
//     }

//     rooms
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (1081927349289874 as usize).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (0 as usize).solution());
    }
}
