use std::{fs, time::Instant};

use crate::Operation::{Append, Backspace, Divide, Multiply, Octal, Replace};

enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn perform_operation(value: usize, operation: &Operation) -> usize {
    match operation {
        Append(a) => value * 10 + a,
        Multiply(a) => value * a,
        Divide(a) => value / a,
        Replace(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<usize>()
            .unwrap(),
        Operation::Octal => format!("{value:o}").parse::<usize>().unwrap(),
        Backspace => {
            let mut string = value.to_string();
            if string.len() == 1 {
                0
            } else {
                string.pop();
                string.parse::<usize>().unwrap()
            }
        }
    }
}

fn perfom_operations(operations: &Vec<Operation>) -> usize {
    let mut value = 0;
    for operation in operations {
        value = perform_operation(value, &operation)
    }
    value
}

fn add_to_list(list: &mut Vec<usize>, value: usize) -> bool {
    let result = list.binary_search(&value);
    match result {
        Ok(_) => true,
        Err(i) => {
            list.insert(i, value);
            false
        }
    }
}

const INPUT: [Operation; 9] = [
    Divide(3),
    Append(7),
    Multiply(9),
    Replace(0, 1),
    Append(9),
    Multiply(6),
    Backspace,
    Replace(1, 9),
    Octal,
];

pub fn day5_part1(_input: &str) -> usize {
    let mut possible = vec![0];

    let mut set: Vec<Operation> = Vec::new();
    for i in INPUT {
        set.push(i);
        add_to_list(&mut possible, perfom_operations(&set));
        for j in INPUT {
            set.push(j);
            add_to_list(&mut possible, perfom_operations(&set));
            for k in INPUT {
                set.push(k);
                add_to_list(&mut possible, perfom_operations(&set));
                set.pop();
            }
            set.pop();
        }
        set.pop();
    }

    possible.iter().sum()
}

fn brute_force(value: usize, possible: &mut Vec<usize>) {
    for operation in INPUT {
        let result = perform_operation(value, &operation);
        if !(result > 9999 || add_to_list(possible, result)) {
            brute_force(result, possible);
        }
    }
}

pub fn day5_part2(_input: &str) -> usize {
    let mut possible = vec![0];
    brute_force(0, &mut possible);
    possible.iter().sum()
}

fn main() {
    let binding = fs::read_to_string("input/day05.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day 5, Part 1: {} (took {:?})",
        day5_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 5, Part 2: {} (took {:?})",
        day5_part2(input),
        time.elapsed()
    );
}
