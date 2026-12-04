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

        'outer: loop {
            let mut slots = vec!['-'; guess];
            for (position, char) in positions.iter() {
                let offset = position % guess;
                if slots[offset] == '-' || slots[offset] == **char {
                    slots[offset] = **char;
                } else {
                    guess += 1;
                    continue 'outer;
                }
            }
            break;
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

    'outer: loop {
        let mut slots = vec!['-'; instructions];
        for (position, char) in positions.iter() {
            let offset = position % instructions;
            if slots[offset] == '-' || slots[offset] == **char {
                slots[offset] = **char;
            } else {
                instructions += 1;
                continue 'outer;
            }
        }
        break;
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
