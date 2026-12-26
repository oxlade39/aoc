use core::str;
use std::{i64, str::FromStr, time::Instant, usize};

use aoclib::{input, neighbour, timing};
use hashbrown::{HashMap, HashSet};
use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> usize {
    let mut mappings = HashMap::new();
    for l in txt.lines() {
        let (left, right) = l.split_once("-").unwrap();
        let left: usize = left.parse().unwrap();
        let items: Vec<usize> = right.split(",").map(|n| n.parse().unwrap()).collect();

        for item in items {
            let e = mappings.entry(left.clone()).or_insert(vec![]);
            e.push(item.clone());

            let e = mappings.entry(item).or_insert(vec![]);
            e.push(left);
        }
    }

    let corners: Vec<_> =  mappings.iter()
        .filter_map(|(k, v)| match v.len() {
            2 => Some(*k),
            _ => None
        })
        .collect();

    for item in mappings.keys() {
        let mut distances = HashSet::new();
        for corner in &corners {
            let p = bfs(*item, *corner, &mappings);
            distances.insert(p);
        }
        if distances.len() == 1 {
            return *item;
        }
    }
    99
}

fn part2(txt: &str) -> i64 {
    0
}

fn bfs(
    from: usize,
    to: usize,
    connections: &HashMap<usize, Vec<usize>>,
) -> usize {
    bfs1(vec![from], &mut HashSet::from_iter(vec![from]), 0, to, connections)
}

fn bfs1(
    search_space: Vec<usize>,
    seen: &mut HashSet<usize>,
    depth: usize,
    target: usize,
    connections: &HashMap<usize, Vec<usize>>
) -> usize {
    let mut next_search_space: Vec<usize> = vec![];

    for next in search_space {
        if next == target {
            return depth;
        }
        for neighbour in connections.get(&next).unwrap_or(&vec![]) {
            if seen.insert(*neighbour) {
                next_search_space.push(*neighbour);
            }
        }
    }
    
    bfs1(next_search_space, seen, depth + 1, target, connections)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(6, part1(test_input));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(1487, part1(test_input));
    }

    #[test]
    fn test_input_pt2() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(0, part2(test_input));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(0, part2(test_input));
    }
}
