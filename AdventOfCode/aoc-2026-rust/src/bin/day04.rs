use std::fs;

pub fn day4_part1(input: &str) -> usize {
    input.lines().count()
}

pub fn day4_part2(input: &str) -> usize {
    input.lines().count()
}

fn main() {
    let input = fs::read_to_string("input/day04.txt").unwrap();
    println!("Day 4, Part 1: {}", day4_part1(&input));
    println!("Day 4, Part 2: {}", day4_part2(&input));
}