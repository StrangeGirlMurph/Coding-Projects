use std::{
    collections::{HashSet, VecDeque},
    fs,
    time::Instant,
};

use crate::Direction::{Down, Left, Right, Up};

#[derive(Debug, PartialEq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

fn get_opposite(dir: &Direction) -> Direction {
    match dir {
        Up => Down,
        Right => Left,
        Down => Up,
        Left => Right,
    }
}

fn get_possible_moves_for_robot((x, y): (usize, usize), grid: &Vec<Vec<char>>) -> Vec<Direction> {
    let mut directions = Vec::new();
    if ['.', 'S'].contains(grid.get(y - 1).unwrap().get(x).unwrap()) {
        directions.push(Up);
    }
    if ['.', 'S'].contains(grid.get(y).unwrap().get(x + 1).unwrap()) {
        directions.push(Right);
    }
    if ['.', 'S'].contains(grid.get(y + 1).unwrap().get(x).unwrap()) {
        directions.push(Down);
    }
    if ['.', 'S'].contains(grid.get(y).unwrap().get(x - 1).unwrap()) {
        directions.push(Left);
    }

    directions
}

fn get_next_position((x, y): (usize, usize), dir: &Direction) -> (usize, usize) {
    match dir {
        Up => (x, y - 1),
        Right => (x + 1, y),
        Down => (x, y + 1),
        Left => (x - 1, y),
    }
}

pub fn day10_part1(input: &str) -> usize {
    let regions = input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.chars().collect::<Vec<char>>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut product = 1;
    for region in regions.iter() {
        let mut sum = 0;
        for start in region[1]
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == '@')
            .map(|(i, _)| i)
        {
            let mut queue = VecDeque::from([(Up, (start, 1usize), 0)]);
            let mut explored = vec![(start, 1usize)];
            while !queue.is_empty() {
                let (from, pos, steps) = queue.pop_back().unwrap();
                if region[pos.1][pos.0] == 'S' {
                    sum += steps;
                    break;
                }

                get_possible_moves_for_robot(pos, region)
                    .into_iter()
                    .filter(|dir| *dir != from)
                    .for_each(|dir| {
                        let next = get_next_position(pos, &dir);
                        if !explored.contains(&next) {
                            explored.push(next);
                            queue.push_front((get_opposite(&dir), next, steps + 1));
                        }
                    });
            }
        }
        product *= sum;
    }

    product
}

fn get_possible_moves_for_robots(
    positions: &Vec<(usize, usize)>,
    grid: &Vec<Vec<char>>,
) -> Vec<Direction> {
    let mut directions = Vec::new();
    if positions
        .iter()
        .map(|pos| get_possible_moves_for_robot(*pos, grid))
        .any(|dirs| dirs.contains(&Up))
    {
        directions.push(Up);
    }
    if positions
        .iter()
        .map(|pos| get_possible_moves_for_robot(*pos, grid))
        .any(|dirs| dirs.contains(&Right))
    {
        directions.push(Right);
    }
    if positions
        .iter()
        .map(|pos| get_possible_moves_for_robot(*pos, grid))
        .any(|dirs| dirs.contains(&Down))
    {
        directions.push(Down);
    }
    if positions
        .iter()
        .map(|pos| get_possible_moves_for_robot(*pos, grid))
        .any(|dirs| dirs.contains(&Left))
    {
        directions.push(Left);
    }

    directions
}

fn get_next_positions(
    positions: &Vec<(usize, usize)>,
    dir: &Direction,
    grid: &Vec<Vec<char>>,
) -> Vec<(usize, usize)> {
    positions
        .iter()
        .map(|pos| {
            let next = get_next_position(*pos, dir);
            if grid[next.1][next.0] == '#' {
                *pos
            } else {
                next
            }
        })
        .collect()
}

// Should work in theory but is too slow
pub fn day10_part2(input: &str) -> usize {
    let mut regions = input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.chars().collect::<Vec<char>>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut product = 1;
    for region in regions.iter_mut() {
        let starts: Vec<_> = region[1]
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == '@')
            .map(|(i, _)| (i, 1))
            .collect();

        for start in starts.iter() {
            region[1][start.0] = '.';
        }

        let mut queue = VecDeque::from([(starts.clone(), 0)]);
        let mut explored = HashSet::from([starts]);
        while !queue.is_empty() {
            let (positions, steps) = queue.pop_back().unwrap();
            if positions.iter().all(|&(x, y)| region[y][x] == 'S') {
                println!("{steps}");
                product *= steps;
                break;
            }

            get_possible_moves_for_robots(&positions, region)
                .iter()
                .for_each(|dir| {
                    let next = get_next_positions(&positions, dir, &region);
                    if explored.insert(next.clone()) {
                        queue.push_front((next, steps + 1));
                    }
                });
        }
    }

    product
}

fn main() {
    let binding = fs::read_to_string("input/day10.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day 10, Part 1: {} (took {:?})",
        day10_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 10, Part 2: {} (took {:?})",
        day10_part2(input),
        time.elapsed()
    );
}
