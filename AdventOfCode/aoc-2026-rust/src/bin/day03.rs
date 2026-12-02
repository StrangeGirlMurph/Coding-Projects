use std::{fs, time::Instant};

pub fn day3_part1(input: &str) -> usize {
    input.lines().count()
}

pub fn day3_part2(input: &str) -> usize {
    input.lines().count()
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
