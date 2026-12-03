use std::{fs, time::Instant};

pub fn day3_part1(input: &str) -> usize {
    let grid = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|char| char == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let tree_grid: Vec<(usize, Vec<usize>)> = grid
        .iter()
        .enumerate()
        .map(|(i, line)| {
            (
                i,
                line.iter()
                    .enumerate()
                    .filter_map(|(i, c)| c.then_some(i))
                    .collect(),
            )
        })
        .collect();

    let mut count = 0;

    tree_grid.iter().for_each(|(anchor_row, anchor_line)| {
        anchor_line.iter().enumerate().for_each(|(i, anchor_col)| {
            anchor_line.iter().skip(i + 1).for_each(|ref_col| {
                let length = ref_col - anchor_col;
                let second_row = anchor_row + length;

                if match grid.get(second_row) {
                    Some(e) => e[*anchor_col] && e[*ref_col],
                    None => false,
                } {
                    count += 1;
                }
            });
        });
    });

    count
}

pub fn day3_part2(input: &str) -> usize {
    let grid = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|char| char == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let tree_grid: Vec<(usize, Vec<usize>)> = grid
        .iter()
        .enumerate()
        .map(|(i, line)| {
            (
                i,
                line.iter()
                    .enumerate()
                    .filter_map(|(i, c)| c.then_some(i))
                    .collect(),
            )
        })
        .collect();

    let mut count = 0;

    tree_grid.iter().for_each(|(anchor_row, anchor_line)| {
        anchor_line.iter().enumerate().for_each(|(i, anchor_col)| {
            // normal squares
            anchor_line.iter().skip(i + 1).for_each(|ref_col| {
                let length = ref_col - anchor_col;
                let second_row = anchor_row + length;

                if match grid.get(second_row) {
                    Some(e) => e[*anchor_col] && e[*ref_col],
                    None => false,
                } {
                    count += 1;
                }
            });
            // rotated squares
            tree_grid
                .iter()
                // references below that would create a left corner out of left bounds
                .take(anchor_row + anchor_col + 1)
                .skip(*anchor_row + 1)
                .for_each(|(reference_row, reference_line)| {
                    reference_line
                        .iter()
                        .skip_while(|i| *i <= anchor_col)
                        // references to the right of that would create a bottom corner out of the lower bounds
                        .take_while(|i| grid.len() >= reference_row + (*i - anchor_col))
                        .for_each(|reference_col| {
                            let dx = reference_col - anchor_col;
                            let dy = reference_row - anchor_row;

                            if let Some(bottom_line) = grid.get(reference_row + dx)
                                && *bottom_line.get(reference_col - dy).unwrap_or(&false)
                                && grid[anchor_row + dx][anchor_col - dy]
                            {
                                count += 1;
                            }
                        });
                });
        });
    });

    count
}

fn main() {
    let input = fs::read_to_string("input/day03.txt").unwrap();
    let time = Instant::now();
    println!(
        "Day 3, Part 1: {} (took {:?})",
        day3_part1(&input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day 3, Part 2: {} (took {:?})",
        day3_part2(&input),
        time.elapsed()
    );
}
