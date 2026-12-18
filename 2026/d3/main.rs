use core::str;
use std::{
    fmt::{self, Write},
    time::Instant,
};

use aoclib::{
    grid::{FromChar, Grid, GridPosition},
    timing,
};

fn main() {
    let input = include_str!("input.txt");
    let now = Instant::now();
    println!("part1: {}", part1(input));
    println!("part2: {}", part2(input));
    println!("{}", timing::format_elapsed_time(now.elapsed()));
}

fn part1(txt: &str) -> i64 {
    let g: Grid<Tile> = txt.parse().unwrap();
    let width = g.width();
    let height = g.height();

    // println!("w x h = {} x {}", width, height);

    let mut count = 0;

    for h in 0..height {
        for w in 0..width {
            let max_len = (width - w).min(height - h);

            for offset in 1..max_len {
                // println!("w, h, o = {}, {}, {}", w, h, offset);

                let top_left = g.at(&GridPosition::new(w, h));
                let top_right = g.at(&GridPosition::new(w + offset, h));
                let bottom_left = g.at(&GridPosition::new(w, h + offset));
                let bottom_right = g.at(&GridPosition::new(w + offset, h + offset));

                if top_left == &Tile::Tree
                    && top_right == &Tile::Tree
                    && bottom_left == &Tile::Tree
                    && bottom_right == &Tile::Tree
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(txt: &str) -> usize {
    let g: Grid<Tile> = txt.parse().unwrap();
    let width = g.width();
    let height = g.height();

    // println!("w x h = {} x {}", width, height);

    let mut count = 0;

    for h in 0..height {
        for w in 0..width {
            let max_len = (width - w).min(height - h);
            for sq_len in 1..max_len {
                count += count_squares(&g, GridPosition::new(w, h), sq_len);
            }
        }
    }

    count
}

fn count_squares(g: &Grid<Tile>, p: GridPosition, sq_length: usize) -> usize {
    let mut count = 0;

    let top_left = p;
    let top_right = GridPosition::new(p.col + sq_length, p.row);
    let bottom_left = GridPosition::new(p.col, p.row + sq_length);
    let bottom_right = GridPosition::new(p.col + sq_length, p.row + sq_length);

    if g.at(&top_left) == &Tile::Tree
        && g.at(&top_right) == &Tile::Tree
        && g.at(&bottom_left) == &Tile::Tree
        && g.at(&bottom_right) == &Tile::Tree
    {
        count += 1;
    }

    for rotation in 1..sq_length {
        let new_top_left = GridPosition::new(top_left.col + rotation, top_left.row);
        let new_top_right = GridPosition::new(top_right.col, top_right.row + rotation);
        let new_bottom_right = GridPosition::new(bottom_right.col - rotation, bottom_right.row);
        let new_bottom_left = GridPosition::new(bottom_left.col, bottom_left.row - rotation);

        if g.at(&new_top_left) == &Tile::Tree
            && g.at(&new_top_right) == &Tile::Tree
            && g.at(&new_bottom_left) == &Tile::Tree
            && g.at(&new_bottom_right) == &Tile::Tree
        {
            count += 1;
        }
    }

    count
}

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
enum Tile {
    Tree,
    Ground,
}

impl FromChar for Tile {
    type Err = String;

    fn from_char(c: char) -> Result<Self, Self::Err> {
        match c {
            '#' => Ok(Tile::Tree),
            '.' => Ok(Tile::Ground),
            other => Err(format!("{}", other).to_string()),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Tree => f.write_char('#'),
            Tile::Ground => f.write_char('.'),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_input_pt1() {
        let test_input = include_str!("input.test.txt");
        assert_eq!(30, part1(test_input));
    }

    #[test]
    fn input_pt1() {
        let test_input = include_str!("input.txt");
        assert_eq!(374, part1(test_input));
    }

    #[test]
    fn test_input_pt2_a() {
        let test_input = "#..#..#
             .......
             .......
             #..#..#
             .......
             .......
             #..#..#";
        assert_eq!(6, part2(test_input));
    }

    #[test]
    fn test_input_pt2_b() {
        let test_input = "#.###
             .##.#
             ##.##
             .#.#.
             .##.#";
        assert_eq!(5, part2(test_input));
    }

    #[test]
    fn test_input_pt2_c() {
        let test_input = "#######
             #######
             #######
             #######
             #######
             #######
             #######";
        assert_eq!(196, part2(test_input));
    }

    #[test]
    fn input_pt2() {
        let test_input = include_str!("input.txt");
        assert_eq!(1920, part2(test_input));
    }
}
