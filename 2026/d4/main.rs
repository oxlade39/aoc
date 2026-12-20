use core::str;
use std::{str::FromStr, time::Instant};

use aoclib::timing;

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

fn part2(txt: &str) -> i64 {
    0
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
        let mut left = vec![];
        count_repeat_from(&mut left, &self.0[..])
    }
}

fn count_repeat_from(left: &mut Vec<Color>, right: &[Color]) -> usize {
    if right.is_empty() {
        return left.len();
    }

    if test_repeat_n(&left[..], &right) {
        return left.len();
    }

    let next = &right[0];
    match next {
        Color::Unknown => {
            left.push(Color::Blue);
            let b = count_repeat_from(left, &right[1..]);
            left.pop();
            left.push(Color::Green);
            let g = count_repeat_from(left, &right[1..]);
            left.pop();
            left.push(Color::Orange);
            let o = count_repeat_from(left, &right[1..]);
            left.pop();
            left.push(Color::Red);
            let r = count_repeat_from(left, &right[1..]);
            left.pop();
            left.push(Color::Violet);
            let v = count_repeat_from(left, &right[1..]);
            left.pop();
            left.push(Color::Yellow);
            let y = count_repeat_from(left, &right[1..]);
            left.pop();

            b.min(g).min(o).min(r).min(v).min(y)
        }
        standard => {
            left.push(*standard);
            let c = count_repeat_from(left, &right[1..]);
            left.pop();
            c
        }
    }
}

fn test_repeat_n(repeat: &[Color], remainder: &[Color]) -> bool {
    if repeat.is_empty() {
        return false;
    }

    if remainder.is_empty() {
        return true;
    }

    let end_idx = remainder.len().min(repeat.len());
    let to_test = &remainder[0..end_idx];

    if sub(&repeat[0..to_test.len()], to_test) {
        test_repeat_n(repeat, &remainder[to_test.len()..])
    } else {
        false
    }
}

fn sub(left: &[Color], right: &[Color]) -> bool {
    for i in 0..(left.len().min(right.len())) {
        let l = left[i];
        let r = right[i];
        if l == Color::Unknown || r == Color::Unknown {
            continue;
        }
        if l != r {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_test_repeat_n() {
        let b = vec![Color::Red, Color::Green, Color::Red, Color::Green];
        assert_eq!(true, test_repeat_n(&b[0..2], &b[2..]));
        assert_eq!(false, test_repeat_n(&b[0..1], &b[1..]));
        assert_eq!(false, test_repeat_n(&b[0..3], &b[3..]));
    }

    #[test]
    fn test_test_repeat_early_termination() {
        let b = vec![Color::Red, Color::Green, Color::Red];
        assert_eq!(true, test_repeat_n(&b[0..2], &b[2..]));
    }

    #[test]
    fn test_input_pt1_a() {
        let test_input: Barcode = "rgbrgbrgbr".parse().unwrap();
        assert_eq!(3, test_input.count_repeat());
        let test_input: Barcode = "?rv".parse().unwrap();
        assert_eq!(2, test_input.count_repeat());

        let b: Barcode = "ovyvoovy".parse().unwrap();
        assert_eq!(true, test_repeat_n(&b.0[0..5], &b.0[5..]));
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
        assert_eq!(0, part2(test_input));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(0, part2(test_input));
    }
}
