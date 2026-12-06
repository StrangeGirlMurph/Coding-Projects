use std::{fs, time::Instant};

pub fn day6_part1(input: &str) -> usize {
    let mut neighbors: Vec<Vec<usize>> = vec![Vec::with_capacity(4); 2100];

    input.lines().for_each(|line| {
        let split: Vec<&str> = line.split("-").collect();
        let left: usize = split[0].parse().unwrap();
        let right: Vec<usize> = split[1]
            .split(",")
            .map(|c| c.parse::<usize>().unwrap())
            .collect();

        for i in right {
            neighbors[left].push(i);
            neighbors[i].push(left);
        }
    });

    let lamps = neighbors.iter().filter(|f| f.len() != 0).count();
    let length = lamps.isqrt();

    let mut grid = vec![vec![0usize; length / 2 + 1]; length / 2 + 1];

    // start in the upper-left corner
    grid[0][0] = neighbors.iter().position(|id| id.len() == 2).unwrap();

    for i in 1..length / 2 + 1 {
        let prev = grid[i - 1][i - 1];

        let one = neighbors[prev][0];
        let two = neighbors[prev][1];

        grid[i - 1][i] = one;
        grid[i][i - 1] = two;

        neighbors[prev].clear();

        let id = neighbors
            .iter()
            .position(|id| id.contains(&one) && id.contains(&two))
            .unwrap();
        grid[i][i] = id;

        neighbors[id] = neighbors[id]
            .clone()
            .into_iter()
            .filter(|x| *x != one && *x != two)
            .collect();
    }

    grid[length / 2][length / 2]
}

pub fn day6_part2(input: &str) -> usize {
    let mut neighbors: Vec<Vec<usize>> = vec![vec![]; 2100];

    input.lines().for_each(|line| {
        let split: Vec<&str> = line.split("-").collect();
        let left: usize = split[0].parse().unwrap();
        let right: Vec<usize> = split[1]
            .split(",")
            .map(|c| c.parse::<usize>().unwrap())
            .collect();

        for i in right {
            neighbors[left].push(i);
            neighbors[i].push(left);
        }
    });

    let lamps = neighbors.iter().filter(|f| f.len() != 0).count();
    let length = lamps.isqrt();

    let mut grid = vec![vec![0usize; length]; length];

    // start in the upper-left corner
    let start = neighbors.iter().position(|id| id.len() == 2).unwrap();
    grid[0][0] = start;
    neighbors[start].clear();

    grid[0][1] = neighbors
        .iter()
        .position(|id| id.contains(&grid[0][0]))
        .unwrap();
    grid[1][0] = neighbors
        .iter()
        .rposition(|id| id.contains(&grid[0][0]))
        .unwrap();

    // fill first half
    for i in 2..length {
        // deterministic in-betweens
        for j in 1..i {
            let y = i - j;
            let x = j;
            let up = grid[y - 1][x];
            let left = grid[y][x - 1];

            grid[y][x] = neighbors
                .iter()
                .position(|id| id.contains(&up) && id.contains(&left))
                .unwrap();
        }

        // fill edges
        grid[0][i] = *neighbors[grid[0][i - 1]]
            .iter()
            .find(|x| **x != grid[0][i - 2] && **x != grid[1][i - 1])
            .unwrap();
        grid[i][0] = *neighbors[grid[i - 1][0]]
            .iter()
            .find(|x| **x != grid[i - 2][0] && **x != grid[i - 1][1])
            .unwrap();

        // clean up
        for j in 0..i {
            neighbors[grid[i - j - 1][j]].clear();
        }
    }

    // fill second half
    for i in 1..length {
        // deterministic in-betweens
        for j in i..length {
            let y = j;
            let x = length - (j - i) - 1;
            let up = grid[y - 1][x];
            let left = grid[y][x - 1];
            grid[y][x] = neighbors
                .iter()
                .position(|id| id.contains(&up) && id.contains(&left))
                .unwrap();
        }

        // clean up
        for j in (i - 1)..length {
            neighbors[grid[j][length - (j - i) - 2]].clear();
        }
    }

    let tmp = grid.iter().position(|a| a.contains(&1)).unwrap();
    let a1 = (grid[tmp].iter().position(|b| *b == 1).unwrap(), tmp);
    let tmp = grid.iter().position(|a| a.contains(&2)).unwrap();
    let a2 = (grid[tmp].iter().position(|b| *b == 2).unwrap(), tmp);
    let tmp = grid.iter().position(|a| a.contains(&3)).unwrap();
    let a3 = (grid[tmp].iter().position(|b| *b == 3).unwrap(), tmp);
    let tmp = grid.iter().position(|a| a.contains(&2026)).unwrap();
    let x = (grid[tmp].iter().position(|b| *b == 2026).unwrap(), tmp);

    let b1 = (47, 30);
    let b2 = (29, 59);
    let b3 = (56, 35);

    println!("{:?},{:?},{:?}", a1, a2, a3);
    println!("{:?},{:?},{:?}", b1, b2, b3);
    println!("{:?}", x);

    0
}

fn main() {
    let binding = fs::read_to_string("input/day06.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day 6, Part 1: {} (took {:?})",
        day6_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 6, Part 2: {} (took {:?})",
        day6_part2(input),
        time.elapsed()
    );
}
