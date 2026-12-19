use core::fmt;

use crate::utils::{
    grid::iterators::{ADJ_FOUR, ADJ_FOUR_POINT2D},
    points::point2d::Point2d,
};

use super::iterators::{
    Diagonals, DiagonalsPoint2d, EightConnected, FourConnected, FourConnectedPoint2d,
    FourConnectedUnbound, FourConnectedUnboundPoint2d, Positions, PositionsPoint2d,
};

#[derive(Debug, Clone)]
pub struct Grid<T> {
    pub data: Vec<T>,
    pub width: usize,
    pub height: usize,
}

impl Grid<u8> {
    pub fn parse(input: &str) -> Self {
        let mut h = 0;
        let k = input
            .lines()
            .inspect(|_| h += 1)
            .map(|x| x.bytes())
            .flatten()
            .collect();

        Grid::<u8>::from_vec_height(k, h)
    }
}

impl<T: Clone> Grid<T> {
    pub fn new_with(value: T, width: usize, height: usize) -> Self {
        Self {
            data: vec![value; width * height],
            width,
            height,
        }
    }
}

impl<T> Grid<T> {
    pub fn empty() -> Self {
        Grid {
            data: Vec::new(),
            width: 0,
            height: 0,
        }
    }

    pub fn set_height_from_width(&mut self, width: usize) {
        self.height = self.data.len() / width;
        self.width = width;
    }

    pub fn set_width_from_height(&mut self, height: usize) {
        self.width = self.data.len() / height;
        self.height = height;
    }

    pub fn same_size_with<U: Clone>(&self, value: U) -> Grid<U> {
        Grid {
            height: self.height,
            width: self.width,
            data: vec![value; self.width * self.height],
        }
    }

    pub fn find(&self, value: T) -> Option<Point2d>
    where
        T: std::cmp::PartialEq,
    {
        if let Some(i) = self.data.iter().position(|x| *x == value) {
            Some(Point2d::new(
                (i % self.width) as isize,
                (i / self.width) as isize,
            ))
        } else {
            None
        }
    }

    pub fn from_vec_width(vec: Vec<T>, width: usize) -> Self {
        Self {
            height: vec.len() / width,
            width,
            data: vec,
        }
    }

    pub fn from_vec_height(vec: Vec<T>, height: usize) -> Self {
        Self {
            height,
            width: vec.len() / height,
            data: vec,
        }
    }

    pub fn new(vec: Vec<T>, width: usize, height: usize) -> Self {
        Self {
            data: vec,
            width,
            height,
        }
    }

    pub fn row(&self, y: usize) -> &[T] {
        &self.data[self.width * y..(self.width * y + self.width)]
    }

    pub fn row_mut(&mut self, y: usize) -> &mut [T] {
        &mut self.data[self.width * y..(self.width * y + self.width)]
    }

    pub fn index(&self, x: usize, y: usize) -> &T {
        &self.data[self.width * y + x]
    }

    pub fn index_mut(&mut self, x: usize, y: usize) -> &mut T {
        &mut self.data[self.width * y + x]
    }

    pub fn up(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        if y <= 0 {
            return None;
        }

        Some((x, y - 1))
    }

    pub fn down(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        if y >= self.height - 1 {
            return None;
        }

        Some((x, y + 1))
    }

    pub fn right(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        if x >= self.width - 1 {
            return None;
        }

        Some((x + 1, y))
    }

    pub fn left(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        if x <= 0 {
            return None;
        }

        Some((x - 1, y))
    }

    pub fn move_dir(&self, p: &Point2d, dir: usize, distance: isize) -> Option<Point2d> {
        let n = p + ADJ_FOUR_POINT2D[dir] * distance;
        self.contains(&n).then_some(n)
    }

    pub fn contains(&self, p: &Point2d) -> bool {
        !(p.x < 0 || p.x >= self.width as isize || p.y < 0 || p.y >= self.height as isize)
    }

    pub fn get(&self, p: &Point2d) -> Option<&T> {
        self.contains(p).then_some(&self[p])
    }

    pub fn four_connected(&self, point: &Point2d) -> FourConnectedPoint2d {
        FourConnectedPoint2d {
            x: point.x as usize,
            y: point.y as usize,
            height: self.height,
            width: self.width,
            current: 0,
        }
    }

    pub fn four_connected_unbound(&self, point: &Point2d) -> FourConnectedUnboundPoint2d {
        FourConnectedUnboundPoint2d {
            x: point.x,
            y: point.y,
            height: self.height,
            width: self.width,
            current: 0,
        }
    }

    pub fn diagonals(&self, point: &Point2d) -> DiagonalsPoint2d {
        DiagonalsPoint2d {
            x: point.x,
            y: point.y,
            height: self.height,
            width: self.width,
            current: 0,
        }
    }

    pub fn positions(&self) -> Positions {
        Positions {
            height: self.height,
            width: self.width,
            index: 0,
        }
    }

    pub fn positions_point2d(&self) -> PositionsPoint2d {
        PositionsPoint2d {
            height: self.height,
            width: self.width,
            index: 0,
        }
    }
}

impl<T> std::ops::Index<(usize, usize)> for Grid<T> {
    fn index(&self, index: (usize, usize)) -> &T {
        self.index(index.0, index.1)
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut T {
        self.index_mut(index.0, index.1)
    }
}

impl<T> std::ops::Index<(isize, isize)> for Grid<T> {
    fn index(&self, index: (isize, isize)) -> &T {
        self.index(index.0 as usize, index.1 as usize)
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<(isize, isize)> for Grid<T> {
    fn index_mut(&mut self, index: (isize, isize)) -> &mut T {
        self.index_mut(index.0 as usize, index.1 as usize)
    }
}

impl<T> std::ops::Index<(i32, i32)> for Grid<T> {
    fn index(&self, index: (i32, i32)) -> &T {
        self.index(index.0 as usize, index.1 as usize)
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<(i32, i32)> for Grid<T> {
    fn index_mut(&mut self, index: (i32, i32)) -> &mut T {
        self.index_mut(index.0 as usize, index.1 as usize)
    }
}

impl<T> std::ops::Index<Point2d> for Grid<T> {
    fn index(&self, index: Point2d) -> &T {
        self.index(index.x as usize, index.y as usize)
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<Point2d> for Grid<T> {
    fn index_mut(&mut self, index: Point2d) -> &mut T {
        self.index_mut(index.x as usize, index.y as usize)
    }
}

impl<T> std::ops::Index<&Point2d> for Grid<T> {
    fn index(&self, index: &Point2d) -> &T {
        self.index(index.x as usize, index.y as usize)
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<&Point2d> for Grid<T> {
    fn index_mut(&mut self, index: &Point2d) -> &mut T {
        self.index_mut(index.x as usize, index.y as usize)
    }
}

// impl<T: std::fmt::Debug> std::fmt::Display for Vec2d<T> {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         let mut str = String::new();
//         for i in 0..self.height {
//             if i != 0 {
//                 str.push_str(", ");
//             }
//             str.push_str(&format!("{:?}", &self.row(i)));
//             str.push('\n');
//         }
//         write!(f, "{}", str)
//     }
// }

impl std::fmt::Display for Grid<bool> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut str = String::new();
        for i in 0..self.height {
            str.push_str(" ");
            let row = self.row(i);
            for j in 0..self.width {
                if row[j] {
                    str.push('#');
                } else {
                    str.push_str(".");
                }
            }
            str.push('\n');
        }
        write!(f, "{}", str)
    }
}

impl std::fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut str = String::new();
        for i in 0..self.height {
            str.push_str(" ");
            let row = self.row(i);
            for j in 0..self.width {
                let byte = row[j];
                str.push(byte as char);
            }
            str.push('\n');
        }
        write!(f, "{}", str)
    }
}

// impl std::fmt::Display for Grid<usize> {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         let mut str = String::new();
//         for i in 0..self.height {
//             str.push_str(" ");
//             let row = self.row(i);
//             for j in 0..self.width {
//                 let byte = row[j];
//                 str.push(byte as char);
//             }
//             str.push('\n');
//         }
//         write!(f, "{}", str)
//     }
// }

// fn walk(p: Point2d, end: &Point2d, mut d: usize, map: &Grid<u8>) -> Option<WalkResult> {
//     let mut turns = 0;
//     let mut steps = 0;
//     let mut current = p;
//     loop {
//         if current == *end {
//             return Some(WalkResult {
//                 pos: current,
//                 dir: d,
//                 steps: steps,
//                 turns: turns,
//             });
//         }

//         let mut n = current.dir4(d);
//         let empty = count_empty_paths(&current, d, map);
//         match empty {
//             0 => {
//                 return None;
//             }
//             1 => {
//                 if map[n] == b'#' {
//                     if let Some(ed) = get_first_empty_path(&current, d, map) {
//                         turns += 1;
//                         d = ed;
//                         n = current.dir4(d);
//                     }
//                 }
//             }
//             _ => {
//                 if current == p {
//                     return None;
//                 }

//                 return Some(WalkResult {
//                     pos: current,
//                     dir: d,
//                     steps: steps,
//                     turns: turns,
//                 });
//             }
//         }
//         current = n;
//         steps += 1;
//     }
// }

// #[derive(Debug)]
// struct WalkResult {
//     pos: Point2d,
//     dir: usize,
//     steps: usize,
//     turns: usize,
// }

// fn get_first_empty_path(p: &Point2d, d: usize, map: &Grid<u8>) -> Option<usize> {
//     for (nx, ny, nd) in map.four_connected_point2d(p) {
//         if (nd + 2) % 4 == d {
//             continue;
//         }

//         if map[(nx, ny)] == b'#' {
//             continue;
//         }

//         return Some(nd);
//     }
//     None
// }

// fn count_empty_paths(p: &Point2d, d: usize, map: &Grid<u8>) -> usize {
//     let mut empty = 0;
//     for (nx, ny, nd) in map.four_connected_point2d(p) {
//         if (nd + 2) % 4 == d {
//             continue;
//         }

//         if map[(nx, ny)] == b'#' {
//             continue;
//         }

//         empty += 1;
//     }
//     empty
// }
