use core::str;
use std::time::Instant;

use aoclib::timing;
use hashbrown::HashMap;
use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for item in txt.lines() {
        let item_n: usize = item.parse().unwrap();
        let e = counts.entry(item_n);
        let it = e.or_insert(0);
        *it += 1;
    }
    let prod: usize = counts
        .iter()
        .sorted_by(|(_, val_a), (_, val_b)| val_a.cmp(val_b).reverse())
        .map(|(k,_ )| k)
        .take(3)
        .product();

    prod
}

fn part2(txt: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for item in txt.lines() {
        let item_n: usize = item.parse().unwrap();
        let e = counts.entry(item_n);
        let it = e.or_insert(0);
        *it += 1;
    }
    let prod: usize = counts
        .iter()
        .sorted_by(|(_, val_a), (_, val_b)| val_a.cmp(val_b))
        .map(|(k,_ )| k)
        .take(3)
        .product();

    prod
}

#[cfg(test)]
mod tests {    
    use crate::*;

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(186276, part1(test_input));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(294403265, part1(test_input));
    }

    #[test]
    fn test_input_pt2() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(193050, part2(test_input));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(27766011, part2(test_input));
    }
}
