use std::collections::HashMap;

use crate::utils::solution::{IntoSolution, Solution};

pub const TITLE: &str = "Snowverload";
const INPUT: &'static str = include_str!("input.txt");

pub fn part1() -> Option<Solution> {
    let (mut g, v, e, ids) = parse();
    dbg!(v, e);

    // Ford-Fulkerson (too slow...)
    let mut seen: Vec<bool> = vec![false; v];
    loop {
        if !path(0, 3, &mut g, usize::MAX, &mut seen) {
            break;
        }
        seen.fill(false);
    }

    let mut seen: Vec<bool> = vec![false; v];
    reachable(0, &mut g, &mut seen);

    // Find wires to cut
    let mut wires: Vec<(usize, usize)> = Vec::new();
    for (i, _) in seen.iter().enumerate().filter(|x| *x.1) {
        for n in g[i].neighbours.iter() {
            if !seen[n.0] {
                wires.push((i, n.0));
                println!("Edge: {}/{}", i, n.0);
            }
        }
    }

    // Cut wires
    for w in wires {
        g[w.0].neighbours.retain(|x| x.0 != w.1);
        g[w.1].neighbours.retain(|x| x.0 != w.0);
    }

    // Partition sizes
    let mut seen: Vec<bool> = vec![false; v];
    let size1 = count(0, &g, &mut seen);
    let size2 = seen.iter().filter(|c| **c == false).count();
    dbg!(size1, size2);

    (size1 * size2).solution()
}

pub fn part2() -> Option<Solution> {
    None
}

fn parse() -> (Vec<Node>, usize, usize, HashMap<String, usize>) {
    let mut g = Vec::<Node>::new();
    let mut ids = HashMap::<String, usize>::new();
    let mut i = 0;
    let mut e = 0;
    for line in INPUT.lines() {
        let (id, ns) = line.split_once(':').unwrap();

        if !ids.contains_key(id) {
            ids.insert(id.to_string(), i);
            i += 1;
            g.push(Node::new());
        }

        let id = ids[id];
        for n in ns.split(' ') {
            if n.is_empty() {
                continue;
            }

            if !ids.contains_key(n) {
                ids.insert(n.to_string(), i);
                i += 1;
                g.push(Node::new());
            }

            let n = ids[n];
            g[id].neighbours.push((n, 1));
            g[n].neighbours.push((id, 1));
            e += 1;
        }
    }
    (g, i, e, ids)
}

fn path(start: usize, goal: usize, g: &mut Vec<Node>, bottleneck: usize, seen: &mut Vec<bool>) -> bool {
    if start == goal {
        return true;
    }

    if bottleneck == 0 {
        return false;
    }

    seen[start] = true;

    for i in 0..g[start].neighbours.len() {
        let (n, capacity) = g[start].neighbours[i];

        if capacity > 0 && !seen[n] {
            let flow = bottleneck.min(capacity);

            if path(n, goal, g, flow, seen) {
                g[start].neighbours[i].1 -= flow;
            
                let pos = g[n].neighbours.iter().position(|x| x.0 == start).unwrap();
                g[n].neighbours[pos].1 += flow;

                return true;
            }
        }
    }

    seen[start] = false;
    return false;
}

fn reachable(start: usize, g: &mut Vec<Node>, seen: &mut Vec<bool>) {
    seen[start] = true;
    for i in 0..g[start].neighbours.len() {
        let (n, capacity) = g[start].neighbours[i];
        if capacity > 0 && !seen[n] {
            reachable(n, g, seen);
        }
    }
}

fn count(start: usize, g: &Vec<Node>, seen: &mut Vec<bool>) -> usize {
    if seen[start] {
        return 0;
    }

    seen[start] = true;

    g[start].neighbours.iter().map(|c| count(c.0, g, seen)).sum::<usize>() + 1
}

#[derive(Debug)]
struct Node {
    neighbours: Vec<(usize, usize)>,
}

impl Node {
    fn new() -> Self {
        Self {
            neighbours: Vec::new()
        }
    }
}