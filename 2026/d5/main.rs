use core::str;
use std::{i64, ops::Div, str::FromStr, time::Instant, usize};

use aoclib::{input, timing};
use hashbrown::HashSet;
use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> usize {
    let Microwave(b) = txt.parse().unwrap();

    let mut items: HashSet<usize> = HashSet::new();

    for x in 0..b.len() {
        for y in 0..b.len() {
            for z in 0..b.len() {
                items.insert(Microwave::calculate(&vec![b[x], b[y], b[z]]));
            }
        }
    }

    items.iter().sum()
}

fn part2(txt: &str) -> usize {
    let Microwave(b) = txt.parse().unwrap();
    let mut numbers: HashSet<usize> = b
        .iter()
        .cloned()
        .filter_map(|item| match item {
            Button::Number(n) => Some(n),
            _ => None,
        })
        .collect();

    let mut new = true;
    while new {
        new = false;
        let mut new_numbers = HashSet::new();
        for n in &numbers {
            for button in &b {
                let next = button.apply(*n);
                if next <= 9999 {
                    new_numbers.insert(next);
                }
            }
        }
        for n in new_numbers {
            new |= numbers.insert(n);
        }
    }

    numbers.iter().sum()
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Button {
    Number(usize),
    Times(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, n: usize) -> usize {
        match self {
            Button::Number(right) => {
                if n == 0 {
                    *right
                } else {
                    n * 10 + right
                }
            }
            Button::Times(right) => n * right,
            Button::Divide(right) => n / right,
            Button::Replace(from, to) => format!("{n}")
                .replace(&format!("{from}"), &format!("{to}"))
                .parse()
                .unwrap(),
            Button::Octal => {
                let mut octal = vec![];
                let mut o = n.div_euclid(8);
                let mut r = n.rem_euclid(8);

                while o != 0 {
                    octal.push(r);
                    r = o.rem_euclid(8);
                    o = o.div_euclid(8);
                }
                octal.push(r);

                let mut octal_val = 0;
                let mut tens = 1;
                for i in 0..octal.len() {
                    octal_val += tens * octal[i];
                    tens *= 10;
                }

                octal_val
            }
            Button::Backspace => n.div_euclid(10),
        }
    }
}

struct Microwave(Vec<Button>);

impl FromStr for Microwave {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons: Vec<Button> = s
            .split(" ")
            .map(|b| match b {
                "[oct]" => Button::Octal,
                "[bksp]" => Button::Backspace,
                other if &other[1..2] == "*" => Button::Times(other[2..3].parse().unwrap()),
                other if &other[1..2] == "/" => Button::Divide(other[2..3].parse().unwrap()),
                other if other.len() == 3 => Button::Number(other[1..2].parse().unwrap()),
                other if &other[2..4] == "->" => {
                    Button::Replace(other[1..2].parse().unwrap(), other[4..5].parse().unwrap())
                }
                other => panic!("unexecpect [{}]", other),
            })
            .collect();

        Ok(Microwave(buttons))
    }
}

impl Microwave {
    fn calculate(buttons: &Vec<Button>) -> usize {
        let mut n = 0;
        for b in buttons {
            n = b.apply(n);
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_parse() {
        let txt = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let Microwave(b) = txt.parse().unwrap();
        assert_eq!(
            b,
            vec![
                Button::Number(9),
                Button::Times(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Octal,
                Button::Backspace
            ]
        );
    }

    #[test]
    fn test_octal() {
        assert_eq!(612, Button::Octal.apply(394));
        assert_eq!(173, Button::Octal.apply(123));
        assert_eq!(255, Button::Octal.apply(173))
    }

    #[test]
    fn test_bksp() {
        assert_eq!(2, Button::Backspace.apply(26));
        assert_eq!(0, Button::Backspace.apply(2));
    }

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(4268, part1(test_input));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(27059, part1(test_input));
    }

    #[test]
    fn test_input_pt2() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(35332647, part2(test_input));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(41879145, part2(test_input));
    }
}
