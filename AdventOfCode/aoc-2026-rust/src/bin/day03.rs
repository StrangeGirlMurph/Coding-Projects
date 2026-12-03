use std::{fs, time::Instant};

pub fn day3_part1(input: &str) -> usize {
    let grid = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|char| char == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut count = 0;

    grid.iter().enumerate().for_each(|(row1, line)| {
        let mut tree_counter = 0;
        let trees = line.iter().enumerate().filter(|(_, c)| **c);
        trees.clone().for_each(|(col1, c)| {
            tree_counter += 1;
            trees.clone().skip(tree_counter).for_each(|(col2, d)| {
                let length = col2 - col1;
                let row2 = row1 + length;

                if match grid.get(row2) {
                    Some(e) => e[col1] && e[col2],
                    None => false,
                } {
                    count += 1;
                }
            });
        });
    });

    count
}

pub fn day3_part2(input: &str) -> usize {
    input.trim().lines().count()
}

fn main() {
    let input = fs::read_to_string("input/day03.txt").unwrap();
    let time = Instant::now();
    println!(
        "Day 3, Part 1: {} (took {:?})",
        day3_part1(&input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 3, Part 2: {}  (took {:?})",
        day3_part2(&input),
        time.elapsed()
    );
}
