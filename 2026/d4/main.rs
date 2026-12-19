use core::str;
use std::{i64, str::FromStr, time::Instant, usize};

use aoclib::{input, timing};
use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> i64 {
    0
}

fn part2(txt: &str) -> i64 {
    0
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown
}

struct Barcode(Vec<Color>);

impl FromStr for Barcode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Barcode(s.chars().map(|c| match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Unknown,
            other => panic!("bad character: [{}]", other)
        }).collect()))
    }
}

fn test_repeat(
    barcode: &Barcode, 
    repeat: &[Color],
    pos: usize) -> bool 
{
    if pos >= barcode.0.len() {
        return true;
    }

    let end_idx = (pos + repeat.len()).min(barcode.0.len());
    let to_test = &barcode.0[pos..end_idx];

    if to_test == &repeat[0..to_test.len()] {
        test_repeat(&barcode, repeat, pos + repeat.len())
    } else {
        false
    }
}

#[cfg(test)]
mod tests {    
    use crate::*;

    #[test]
    fn test_test_repeat() {
        let b = Barcode(vec![Color::Red, Color::Green, Color::Red, Color::Green]);
        assert_eq!(true, test_repeat(&b, &b.0[0..2], 2));
        assert_eq!(false, test_repeat(&b, &b.0[0..1], 1));
        assert_eq!(false, test_repeat(&b, &b.0[0..3], 3));
    }

    #[test]
    fn test_test_repeat_early_termination() {
        let b = Barcode(vec![Color::Red, Color::Green, Color::Red]);
        assert_eq!(true, test_repeat(&b, &b.0[0..2], 2));        
    }

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(0, part1(test_input));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(0, part1(test_input));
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
