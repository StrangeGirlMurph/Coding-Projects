use std::{fs, time::Instant};

pub fn day4_part1(input: &str) -> usize {
    input.lines().count()
}

pub fn day4_part2(input: &str) -> usize {
    input.lines().count()
}

fn main() {
    let binding = fs::read_to_string("input/day04.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day 4, Part 1: {} (took {:?})",
        day4_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 4, Part 2: {} (took {:?})",
        day4_part2(input),
        time.elapsed()
    );
}
