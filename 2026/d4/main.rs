use core::str;
use std::{str::FromStr, time::Instant};

use aoclib::timing;
use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> usize {
    txt.lines()
        .map(|l| {
            let b: Barcode = l.parse().unwrap();
            b.count_repeat()
        })
        .sum()
}

fn part2(txt: &str) -> usize {
    let all: Barcode = txt.lines()
        .join("")
        .parse()
        .unwrap();

    all.count_repeat()
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

struct Barcode(Vec<Color>);

impl FromStr for Barcode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Barcode(
            s.chars()
                .map(|c| match c {
                    'r' => Color::Red,
                    'o' => Color::Orange,
                    'y' => Color::Yellow,
                    'g' => Color::Green,
                    'b' => Color::Blue,
                    'v' => Color::Violet,
                    '?' => Color::Unknown,
                    other => panic!("bad character: [{}]", other),
                })
                .collect(),
        ))
    }
}

impl Barcode {
    fn count_repeat(&self) -> usize {
        for i in 1..self.0.len() {
            let mut all_match = true;
            let mut to_match: Vec<Option<Color>> = vec![None; i];

            // initialise all left items
            for to_set in 0..i {
                to_match[to_set] = match self.0[to_set] {
                    Color::Unknown => None,
                    known => Some(known)
                }
            }
            // println!("[{i}] - to_match: {:?}", to_match);

            for j in i..self.0.len() {                
                let left_idx = j.rem_euclid(i);
                let right = self.0[j];

                if right == Color::Unknown {
                    continue;
                }

                match to_match[left_idx] {
                    Some(item) => if item != right {
                        all_match = false;
                        // println!("[{i}] - {:?} != {:?} @ {j} / {left_idx}", item, right);
                        break;
                    },
                    None => {
                        to_match[left_idx] = Some(right);
                    }
                }
            }
            if all_match {
                return i;
            }
        }

        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_input_pt1_a() {
        let test_input: Barcode = "rgbrgbrgbr".parse().unwrap();
        assert_eq!(3, test_input.count_repeat());
        let test_input: Barcode = "?rv".parse().unwrap();
        assert_eq!(2, test_input.count_repeat());
        let test_input: Barcode = "o??v???y".parse().unwrap();
        assert_eq!(5, test_input.count_repeat());
    }

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(16, part1(test_input));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(7995, part1(test_input));
    }

    #[test]
    fn test_input_pt2() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(29, part2(test_input));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(1813, part2(test_input));
    }
}
