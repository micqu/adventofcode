use std::{collections::HashMap, f32::consts::SQRT_2};

use rand::Rng;

use crate::utils::solution::{IntoSolution, Solution};

pub const TITLE: &str = "Snowverload";
const INPUT: &'static str = include_str!("input.txt");

// stoer-wagner?
// dfs spam?

pub fn part1() -> Option<Solution> {
    // let (mut g, v, e, ids) = parse();
    // dbg!(v, e);
    0.solution()
    // let mut freq = HashMap::<(usize, usize), usize>::new();
    // let mut size1 = 0;
    // let mut size2 = 0;
    // loop {
    //     for _ in 0..100 {
    //         let r = karger_stein(g.clone());
    //         let mut r = r.iter().enumerate().filter(|x| x.1.neighbours.len() > 0);
    //         let r1 = r.next().unwrap();
    //         let r2 = r.next().unwrap();
    
    //         let k = (r1.0.min(r2.0), r1.0.max(r2.0));
    //         *freq.entry(k).or_insert(0) += 1;
    //     }

    //     // Find wires to cut
    //     let mut wires: Vec<(usize, usize)> = Vec::new();
    //     let mut f = freq.iter().collect_vec();
    //     f.sort_unstable_by(|&a, &b| b.1.cmp(a.1));

    //     for (key, value) in f.iter().take(3) {
    //         wires.push((key.0, key.1));
    //         println!("Edge: {}/{}. Count: {}", key.0, key.1, value);
    //     }

    //     // Cut wires
    //     for w in wires {
    //         g[w.0].neighbours.retain(|x| x.0 != w.1);
    //         g[w.1].neighbours.retain(|x| x.0 != w.0);
    //     }

    //     // Partition sizes
    //     let mut seen: Vec<bool> = vec![false; v];
    //     size1 = count(0, &g, &mut seen);
    //     size2 = seen.iter().filter(|c| **c == false).count();
    //     dbg!(size1, size2);

    //     if size1 * size2 != 0 {
    //         break;
    //     }
    // }
    
    // (size1 * size2).solution()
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

fn karger_stein(g: Vec<Node>) -> Vec<Node> {
    let v: f32 = count_nodes(&g) as f32;

    if v <= 6.0 {
        return contract(g, 2.0);
    } else {
        let t = (1.0 + v / SQRT_2).ceil();
        let gc1 = contract(g.clone(), t);
        let gc2 = contract(g.clone(), t);
        
        let g1 = karger_stein(gc1);
        let g2 = karger_stein(gc2);

        let v1 = count_nodes(&g1);
        let v2 = count_nodes(&g2);
        return if v1 < v2 { g1 } else { g2 };
    }
}

fn contract(mut g: Vec<Node>, t: f32) -> Vec<Node> {
    let mut random = rand::thread_rng();

    while (count_nodes(&g) as f32) > t {
        let i = random.gen_range(0..g.len());

        if g[i].neighbours.len() > 0 {
            let j = random.gen_range(0..g[i].neighbours.len());

            let remove = g[i].neighbours[j].0;

            for n in 0..g[remove].neighbours.len() {
                // Move all neighbours from removed to i
                let o = g[remove].neighbours[n];
                g[i].neighbours.push(o);

                // Replace remove index with i
                let pos = g[o.0].neighbours.iter().position(|x| x.0 == remove).unwrap();
                g[o.0].neighbours[pos].0 = i;
            }

            g[i].neighbours.retain(|&x| x.0 != i && x.0 != remove);
            g[remove].neighbours.clear();
        }
    }
    g
}

fn count_nodes(g: &Vec<Node>) -> usize {
    g.iter().filter(|x| x.neighbours.len() > 0).count()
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

fn count(start: usize, g: &Vec<Node>, seen: &mut Vec<bool>) -> usize {
    if seen[start] {
        return 0;
    }

    seen[start] = true;

    g[start].neighbours.iter().map(|c| count(c.0, g, seen)).sum::<usize>() + 1
}

#[derive(Debug, Clone)]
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