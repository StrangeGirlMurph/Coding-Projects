use std::{fs, time::Instant};

pub fn day2_part1(input: &str) -> usize {
    let mut last = 'r';
    input
        .trim()
        .chars()
        .map(|waypoint| {
            let tmp = get_offset(last, waypoint);
            last = waypoint;
            tmp
        })
        .sum()
}

pub fn day2_part2(input: &str) -> usize {
    let mut counts: [usize; 6] = [0; 6];
    input
        .trim()
        .chars()
        .for_each(|color| counts[get_position(color) - 1] += 1);

    let mut distance = 6 * counts[0];
    let mut previous = 'r';
    for (i, count) in counts.iter().enumerate().skip(1).rev() {
        if *count == 0 {
            continue;
        }
        let current = get_waypoint(i);
        distance += get_offset(previous, current);
        distance += 6 * (count - 1);
        previous = current;
    }

    distance
}

fn get_offset(a: char, b: char) -> usize {
    let a = get_position(a);
    let b = get_position(b);
    if b <= a { 6 - (a - b) } else { b - a }
}

fn get_position(waypoint: char) -> usize {
    match waypoint {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => 0,
    }
}

fn get_waypoint(position: usize) -> char {
    "roygbv".chars().nth(position).unwrap()
}

fn main() {
    let input = fs::read_to_string("input/day02.txt").unwrap();
    let time = Instant::now();
    println!(
        "Day 2, Part 1: {} (took {:?})",
        day2_part1(&input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 2, Part 2: {}  (took {:?})",
        day2_part2(&input),
        time.elapsed()
    );
}
