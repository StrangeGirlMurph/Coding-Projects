use std::time::Instant;

pub fn day8_part1() -> String {
    let seed: String = "rvjqnghc".to_string();
    let start: usize = 1239;
    let length: usize = 16;
    let mut s: String = seed;
    let mut n = 1;

    while s.len() <= start + length {
        let addition = &s[n - 1..n + n - 1];
        s.push_str(&addition.chars().rev().collect::<String>());
        n += 1;
    }

    s[start - 1..start + length - 1].to_string()
}

pub fn day8_part2() -> String {
    let seed: String = "rvjqnghc".to_string();
    let start = 100000000000000 + 1239;
    let length = 16;

    let mut solution = String::new();
    for i in start..start + length {
        let mut position = i;
        let mut n = 14143000; // 8 + n * (n+1)/2 > 100000000001255
        let mut offset = seed.len() + n * (n + 1) / 2 - n;

        while position > seed.len() {
            while position <= offset {
                n -= 1;
                offset -= n;
            }

            position = n + n - (position - offset);
        }

        solution.push(seed.chars().nth(position - 1).unwrap());
    }

    solution
}

fn main() {
    let time = Instant::now();
    println!(
        "Day 8, Part 1: {} (took {:?})",
        day8_part1(),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 8, Part 2: {} (took {:?})",
        day8_part2(),
        time.elapsed()
    );
}
