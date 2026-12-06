use core::str;
use std::{fs::TryLockError::Error, i64, str::FromStr, time::Instant, usize};

use aoclib::{grid::FromChar, input, timing};
use itertools::Itertools;

use crate::Colour::{Blue, Green, Orange, Red, Violet, Yellow};

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> usize {
    let (_, result) =
        txt.chars()
            .map(|c| Colour::from_char(c).unwrap())
            .fold((Colour::Red, 0), |state, next| {
                let (current, total) = state;
                let d = current.distance(&next);
                (next, total + d)
            });
    result
}

fn part2(txt: &str) -> usize {
    let mut current = Colour::Red;
    let mut tot = 0;
    let all = txt.chars().map(|c| Colour::from_char(c).unwrap()).collect_vec();
    
    let mut remaining = all.clone();

    while !remaining.is_empty() {
        remaining = remaining
            .iter()
            .sorted_by(|a, b| current.distance(a).cmp(&current.distance(b)))
            .cloned()
            .collect_vec();
        let n = remaining.pop().expect("guarded by is_empty");
        tot += current.distance(&n);
        current = n;
    }
    tot
}

#[derive(Debug, Clone, Copy)]
enum Colour {
    // red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    fn index(&self) -> usize {
        match self {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        }
    }

    fn distance(&self, other: &Self) -> usize {
        let from = self.index();
        let to = other.index();

        let n = to as isize - from as isize;
        let d = (n + 5).rem_euclid(6) as usize;
        d + 1
    }
}

impl FromChar for Colour {
    type Err = String;

    fn from_char(c: char) -> Result<Self, Self::Err> {
        match c {
            'r' => Ok(Red),
            'o' => Ok(Orange),
            'y' => Ok(Yellow),
            'g' => Ok(Green),
            'b' => Ok(Blue),
            'v' => Ok(Violet),
            other => Err(format!("Bad input: [{}]", other).to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_distances() {
        assert_eq!(1, Colour::Red.distance(&Colour::Orange));
        assert_eq!(1, Colour::Orange.distance(&Colour::Yellow));

        assert_eq!(5, Colour::Red.distance(&Colour::Violet));

        assert_eq!(1, Colour::Violet.distance(&Colour::Red));
        assert_eq!(6, Colour::Red.distance(&Colour::Red));
    }

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        let lines: Vec<_> = test_input.lines().collect();
        assert_eq!(11, part1(lines[0]));
        assert_eq!(30, part1(lines[1]));
        assert_eq!(35, part1(lines[2]));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(3963, part1(test_input));
    }

    #[test]
    fn test_input_pt2_example() {
        assert_eq!(32, part2("rybryb"));
    }

    #[test]
    fn test_input_pt2() {
        assert_eq!(33, part2("vrvbvg"));
        assert_eq!(55, part2("groovyyoyo"));
        assert_eq!(103, part2("roygbvroygbvroygbv"));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(6427, part2(test_input));
    }
}
