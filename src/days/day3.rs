use std::fs;

pub fn run(test: bool) {
let input_file = if test { "inputs/day3_test.txt" } else { "inputs/day3.txt" };
let input = fs::read_to_string(input_file).expect("Missing input file");

let result = solve(&input);
println!("Day 3: {}", result);
}

fn solve(input: &str) -> i32 {
// TODO: implement
0
}
