use std::iter::from_fn;

use md5::{Digest, Md5};

use crate::{Solution, utils::solution::IntoSolution};

pub const TITLE: &str = "One-Time Pad";

pub fn part1() -> Option<Solution> {
    let mut i = 0;
    let mut seen = vec![Vec::new(); 256];
    let mut hashes = Vec::with_capacity(64);

    while hashes.len() < 64 {
        let digest = format!("{:x}", Md5::digest(format!("{}{}", "zpqevtbw", i)));
        let mut found_three = false;

        for (ch, len) in find_consecutive(&digest) {
            if len >= 5 {
                for &j in &seen[ch as usize] {
                    if i - j <= 1000 {
                        hashes.push(j);
                    }
                }

                seen[ch as usize].clear();
            }

            if len >= 3 && !found_three {
                seen[ch as usize].push(i);
                found_three = true;
            }
        }

        i += 1;
    }

    hashes.sort();
    hashes[63].solution()
}

pub fn part2() -> Option<Solution> {
    let mut i = 0;
    let mut seen = vec![Vec::new(); 256];
    let mut hashes = Vec::with_capacity(64);

    while hashes.len() < 64 {
        let mut digest = format!("{:x}", Md5::digest(format!("{}{}", "zpqevtbw", i)));

        for _ in 0..2016 {
            digest = format!("{:x}", Md5::digest(digest));
        }

        let mut found_three = false;

        for (ch, len) in find_consecutive(&digest) {
            if len >= 5 {
                for &j in &seen[ch as usize] {
                    if i - j <= 1000 {
                        hashes.push(j);
                    }
                }

                seen[ch as usize].clear();
            }

            if len >= 3 && !found_three {
                seen[ch as usize].push(i);
                found_three = true;
            }
        }

        i += 1;
    }

    hashes.sort();
    hashes[63].solution()
}

fn find_consecutive(bytes: &str) -> impl Iterator<Item = (u8, usize)> {
    let mut bytes = bytes.bytes().peekable();

    from_fn(move || {
        let current = bytes.next()?;
        let mut count = 1;

        while bytes.peek() == Some(&current) {
            bytes.next();
            count += 1;
        }

        Some((current, count))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(super::part1(), (16106 as i32).solution());
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(), (22423 as i32).solution());
    }
}
