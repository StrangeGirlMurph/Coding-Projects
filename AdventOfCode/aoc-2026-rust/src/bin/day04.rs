use std::{fs, time::Instant};

pub fn day4_part1(input: &str) -> usize {
    let mut instructions = 0;
    input.lines().for_each(|line| {
        let chars: Vec<char> = line.chars().collect();

        let positions: Vec<_> = chars
            .iter()
            .enumerate()
            .filter(|(_, char)| **char != '?')
            .collect();

        let mut guess = 1;

        loop {
            let mut slots = vec!['-'; guess];
            let mut pass = true;
            for (position, char) in positions.iter() {
                let i = position % guess;
                if slots[i] == '-' || slots[i] == **char {
                    slots[i] = **char;
                } else {
                    pass = false;
                    break;
                }
            }
            if pass {
                break;
            } else {
                guess += 1;
            }
        }

        instructions += guess;
    });

    instructions
}

pub fn day4_part2(input: &str) -> usize {
    let mut instructions = 1;

    let chars: Vec<char> = input.chars().filter(|c| *c != '\n').collect();

    let positions: Vec<_> = chars
        .iter()
        .enumerate()
        .filter(|(_, char)| **char != '?')
        .collect();

    loop {
        let mut slots = vec!['-'; instructions];
        let mut pass = true;
        for (position, char) in positions.iter() {
            let i = position % instructions;
            if slots[i] == '-' || slots[i] == **char {
                slots[i] = **char;
            } else {
                pass = false;
                break;
            }
        }
        if pass {
            break;
        } else {
            instructions += 1;
        }
    }

    instructions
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
