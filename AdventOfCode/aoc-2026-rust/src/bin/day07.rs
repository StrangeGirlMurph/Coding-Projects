use std::{collections::HashMap, fs, time::Instant};

use crate::Instruction::{At, Between, From};

#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    At((isize, isize)),
    From((isize, isize), String),
    Between(String, String),
}

fn get_coordinate(point: &String, instructions: &HashMap<String, Instruction>) -> (isize, isize) {
    let instruction = instructions.get(point).unwrap();
    match instruction {
        At((x, y)) => (*x, *y),
        From((x, y), a) => {
            let a = get_coordinate(a, instructions);
            (x + a.0, y + a.1)
        }
        Between(a, b) => {
            let a = get_coordinate(a, instructions);
            let b = get_coordinate(b, instructions);

            ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        }
    }
}

pub fn day7_part1(input: &str) -> (isize, isize) {
    let mut instructions: HashMap<String, Instruction> = HashMap::new();

    input.lines().for_each(|line| {
        let split: Vec<_> = line.split(" is ").collect();
        let point = split[0];
        let instruction: Instruction = if split[1].contains("at") {
            let nums: Vec<_> = split[1].strip_prefix("at ").unwrap().split(",").collect();
            At((
                nums[0].parse::<isize>().unwrap(),
                nums[1].parse::<isize>().unwrap(),
            ))
        } else if split[1].contains("from") {
            let split: Vec<_> = split[1].split(" from ").collect();
            let nums: Vec<_> = split[0].split(",").collect();
            From(
                (
                    nums[0].parse::<isize>().unwrap(),
                    nums[1].parse::<isize>().unwrap(),
                ),
                split[1].to_string(),
            )
        } else {
            let neighbors: Vec<_> = split[1]
                .strip_prefix("between ")
                .unwrap()
                .split(" and ")
                .collect();
            Between(neighbors[0].to_string(), neighbors[1].to_string())
        };

        instructions.insert(point.to_string(), instruction);
    });

    get_coordinate(&"SHOVEL".to_string(), &instructions)
}

// This isn't working. I've given up on Part 2. It's just not fun.
// Know what has to be done but don't keep on throwing more code on this.
// Current problem with the code:
// `CD is between FTH and PCH` gets overwritten by `CD is +80,+71 from PVDV`
fn get_coordinate2(
    point: &String,
    instructions: &HashMap<String, Instruction>,
) -> Option<(isize, isize)> {
    //println!("{}", point);
    let instruction = instructions.get(point)?.clone();
    match instruction {
        At((x, y)) => Some((x, y)),
        From((x, y), ref a) => {
            let c = get_coordinate2(&a, instructions);
            if let Some(c) = c {
                Some((x + c.0, y + c.1))
            } else {
                let (p, i) = instructions
                    .iter()
                    .find(|(_, i)| if let From(_, b) = i { b == a } else { false })
                    .unwrap()
                    .clone();

                let c = get_coordinate2(p, instructions).unwrap();

                if let From((x, y), _) = i {
                    Some((c.0 - x, c.1 - y))
                } else {
                    panic!("Couldn't find thing")
                }
            }
        }
        Between(ref a, ref b) => {
            let a = get_coordinate2(&a, instructions);
            let b = get_coordinate2(&b, instructions);

            if let Some(a) = a {
                if let Some(b) = b {
                    Some(((a.0 + b.0) / 2, (a.1 + b.1) / 2))
                } else {
                    panic!("Couldn't find thing")
                }
            } else {
                if let Some(_) = b {
                    panic!("Couldn't find thing")
                } else {
                    let (p, _) = instructions
                        .iter()
                        .find(|(p, i)| *p != point && **i == instruction)
                        .unwrap()
                        .clone();

                    get_coordinate2(&p.clone(), instructions)
                }
            }
        }
    }
}

pub fn day7_part2(input: &str) -> (isize, isize) {
    let mut instructions: HashMap<String, Instruction> = HashMap::new();

    input.lines().for_each(|line| {
        let split: Vec<_> = line.split(" is ").collect();
        let point = split[0];
        if split[1].contains("at") {
            let nums: Vec<_> = split[1].strip_prefix("at ").unwrap().split(",").collect();
            instructions.insert(
                point.to_string(),
                At((
                    nums[0].parse::<isize>().unwrap(),
                    nums[1].parse::<isize>().unwrap(),
                )),
            );
        } else if split[1].contains("from") {
            let split: Vec<_> = split[1].split(" from ").collect();
            let nums: Vec<_> = split[0].split(",").collect();
            instructions.insert(
                point.to_string(),
                From(
                    (
                        nums[0].parse::<isize>().unwrap(),
                        nums[1].parse::<isize>().unwrap(),
                    ),
                    split[1].to_string(),
                ),
            );
        } else {
            let neighbors: Vec<_> = split[1]
                .strip_prefix("between ")
                .unwrap()
                .split(" and ")
                .collect();

            instructions.insert(
                point.to_string(),
                Between(neighbors[0].to_string(), neighbors[1].to_string()),
            );
        };
    });

    //println!("{:?}", instructions);

    get_coordinate2(&"X".to_string(), &instructions).expect("should get coordinates for X")
}

fn main() {
    let binding = fs::read_to_string("input/day07.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day 7, Part 1: {:?} (took {:?})",
        day7_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 7, Part 2: {:?} (took {:?})",
        day7_part2(input),
        time.elapsed()
    );
}
