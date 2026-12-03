use std::{fs, time::Instant};

pub fn day7_part1(input: &str) -> usize {
    input.trim().lines().count()
}

pub fn day7_part2(input: &str) -> usize {
    input.trim().lines().count()
}

fn main() {
    let input = fs::read_to_string("input/day07.txt").unwrap();
    let time = Instant::now();
    println!(
        "Day 7, Part 1: {} (took {:?})",
        day7_part1(&input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 7, Part 2: {}  (took {:?})",
        day7_part2(&input),
        time.elapsed()
    );
}