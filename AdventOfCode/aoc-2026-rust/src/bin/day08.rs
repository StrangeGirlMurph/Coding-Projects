use std::{fs, time::Instant};

pub fn day8_part1(input: &str) -> usize {
    input.trim().lines().count()
}

pub fn day8_part2(input: &str) -> usize {
    input.trim().lines().count()
}

fn main() {
    let input = fs::read_to_string("input/day08.txt").unwrap();
    let time = Instant::now();
    println!(
        "Day 8, Part 1: {} (took {:?})",
        day8_part1(&input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 8, Part 2: {}  (took {:?})",
        day8_part2(&input),
        time.elapsed()
    );
}