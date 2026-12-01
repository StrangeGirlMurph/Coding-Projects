use std::{collections::HashMap, fs};

pub fn day1_part1(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::with_capacity(2018);
    input.lines().for_each(|line| {
        let count = counts.entry(line.parse::<usize>().unwrap()).or_insert(0);
        *count += 1;
    });

    let mut entries = counts.iter().collect::<Vec<(&usize, &usize)>>();
    entries.sort_by(|a, b| b.1.cmp(a.1));

    entries[0].0 * entries[1].0 * entries[2].0
}

pub fn day1_part2(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::with_capacity(2018);
    input.lines().for_each(|line| {
        let count = counts.entry(line.parse::<usize>().unwrap()).or_insert(0);
        *count += 1;
    });

    let mut entries = counts.iter().collect::<Vec<(&usize, &usize)>>();
    entries.sort_by(|a, b| a.1.cmp(b.1));

    entries[0].0 * entries[1].0 * entries[2].0
}

fn main() {
    let input = fs::read_to_string("input/day01.txt").unwrap();
    println!("Day 1, Part 1: {}", day1_part1(&input));
    println!("Day 1, Part 2: {}", day1_part2(&input));
}
