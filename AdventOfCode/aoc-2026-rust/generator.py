# for generating the rust files

for i in range(4, 13):
    with open(f"src/bin/day{i:02d}.rs", "w") as file:
        file.write(f"""use std::{{fs, time::Instant}};

pub fn day{i}_part1(input: &str) -> usize {{
    input.lines().count()
}}

pub fn day{i}_part2(input: &str) -> usize {{
    input.lines().count()
}}

fn main() {{
    let binding = fs::read_to_string("input/day{i:02d}.txt").unwrap();
    let input = binding.trim();
    let time = Instant::now();
    println!(
        "Day {i}, Part 1: {{}} (took {{:?}})",
        day{i}_part1(input),
        time.elapsed()
    );
    let time = Instant::now();
    println!(
        "Day {i}, Part 2: {{}} (took {{:?}})",
        day{i}_part2(input),
        time.elapsed()
    );
}}
""")
        file.close()
