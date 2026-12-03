# for generating the rust files

for i in range(3, 13):
    with open(f"src/bin/day{i:02d}.rs", "w") as file:
        file.write(f"""use std::{{fs, time::Instant}};

pub fn day{i}_part1(input: &str) -> usize {{
    input.trim().lines().count()
}}

pub fn day{i}_part2(input: &str) -> usize {{
    input.trim().lines().count()
}}

fn main() {{
    let input = fs::read_to_string("input/day{i:02d}.txt").unwrap();
    let time = Instant::now();
    println!(
        "Day {i}, Part 1: {{}} (took {{:?}})",
        day{i}_part1(&input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day {i}, Part 2: {{}}  (took {{:?}})",
        day{i}_part2(&input),
        time.elapsed()
    );
}}""")
        file.close()
