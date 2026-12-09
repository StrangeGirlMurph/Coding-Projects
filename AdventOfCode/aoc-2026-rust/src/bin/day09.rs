use std::{fs, time::Instant};

use crate::Neighbortype::{Blocks, Connects, Open};

#[derive(PartialEq, Debug)]
enum Neighbortype {
    Blocks,
    Connects,
    Open,
}

#[derive(Debug)]
struct Neighborhood {
    up: Neighbortype,
    right: Neighbortype,
    down: Neighbortype,
    left: Neighbortype,
}

fn get_base_print_time(c: char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => panic!(),
    }
}

fn get_neighborhood(position: (usize, usize), grid: &Vec<Vec<char>>) -> Neighborhood {
    let binding = Vec::new();
    let up = grid
        .get(position.1 - 1)
        .unwrap_or(&binding)
        .get(position.0)
        .unwrap_or(&'#');
    let right = grid
        .get(position.1)
        .unwrap()
        .get(position.0 + 1)
        .unwrap_or(&'#');
    let down = grid
        .get(position.1 + 1)
        .unwrap_or(&binding)
        .get(position.0)
        .unwrap_or(&'#');
    let left = grid
        .get(position.1)
        .unwrap()
        .get(position.0 - 1)
        .unwrap_or(&'#');

    Neighborhood {
        up: if *up == '.' {
            Open
        } else if ['|', 'F', '7'].contains(up) {
            Connects
        } else {
            Blocks
        },
        right: if *right == '.' {
            Open
        } else if ['-', 'J', '7'].contains(right) {
            Connects
        } else {
            Blocks
        },
        down: if *down == '.' {
            Open
        } else if ['|', 'J', 'L'].contains(down) {
            Connects
        } else {
            Blocks
        },
        left: if *left == '.' {
            Open
        } else if ['-', 'F', 'L'].contains(left) {
            Connects
        } else {
            Blocks
        },
    }
}

pub fn day9_part1(input: &str) -> usize {
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    let mut changed = true;
    while changed {
        changed = false;

        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if grid[i][j] == '.' {
                    let nbh = get_neighborhood((j, i), &grid);

                    if nbh.up == Connects && nbh.right == Connects
                        || nbh.down == Blocks && nbh.left == Blocks
                    {
                        grid[i][j] = 'L';
                    } else if nbh.right == Connects && nbh.down == Connects
                        || nbh.left == Blocks && nbh.up == Blocks
                    {
                        grid[i][j] = 'F';
                    } else if nbh.down == Connects && nbh.left == Connects
                        || nbh.up == Blocks && nbh.right == Blocks
                    {
                        grid[i][j] = '7';
                    } else if nbh.left == Connects && nbh.up == Connects
                        || nbh.right == Blocks && nbh.down == Blocks
                    {
                        grid[i][j] = 'J';
                    } else if nbh.up == Connects && nbh.down == Connects
                        || nbh.left == Blocks && nbh.right == Blocks
                    {
                        grid[i][j] = '|';
                    } else if nbh.left == Connects && nbh.right == Connects
                        || nbh.up == Blocks && nbh.down == Blocks
                    {
                        grid[i][j] = '-';
                    }

                    if grid[i][j] != '.' {
                        changed = true;
                    }
                }
            }
        }
    }

    grid.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, c)| **c != '#' && **c != '.')
                .map(|(j, c)| get_base_print_time(*c) * (1 + i + j * 1000))
                .sum::<usize>()
        })
        .sum()
}

pub fn day9_part2(input: &str) -> usize {
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    let mut changed = true;
    while changed {
        changed = false;

        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if grid[i][j] == '.' {
                    let nbh = get_neighborhood((j, i), &grid);

                    if nbh.up == Connects && nbh.right == Connects
                        || nbh.down == Blocks && nbh.left == Blocks
                    {
                        grid[i][j] = 'L';
                    } else if nbh.right == Connects && nbh.down == Connects
                        || nbh.left == Blocks && nbh.up == Blocks
                    {
                        grid[i][j] = 'F';
                    } else if nbh.down == Connects && nbh.left == Connects
                        || nbh.up == Blocks && nbh.right == Blocks
                    {
                        grid[i][j] = '7';
                    } else if nbh.left == Connects && nbh.up == Connects
                        || nbh.right == Blocks && nbh.down == Blocks
                    {
                        grid[i][j] = 'J';
                    } else if nbh.up == Connects && nbh.down == Connects
                        || nbh.left == Blocks && nbh.right == Blocks
                    {
                        grid[i][j] = '|';
                    } else if nbh.left == Connects && nbh.right == Connects
                        || nbh.up == Blocks && nbh.down == Blocks
                    {
                        grid[i][j] = '-';
                    }

                    if grid[i][j] != '.' {
                        changed = true;
                    }
                }
            }
        }
    }

    fs::write(
        "grid",
        grid.iter()
            .map(|row| row.into_iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();

    let start = (
        grid[0].iter().position(|c| *c != '#' && *c != '.').unwrap(),
        0,
    );

    grid.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, c)| **c != '#' && **c != '.')
                .map(|(j, c)| get_base_print_time(*c) * (1 + i + j * 1000))
                .sum::<usize>()
        })
        .sum()
}

fn main() {
    let binding = fs::read_to_string("input/day09.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day 9, Part 1: {} (took {:?})",
        day9_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 9, Part 2: {} (took {:?})",
        day9_part2(input),
        time.elapsed()
    );
}
