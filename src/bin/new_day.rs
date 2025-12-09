use std::fs;
use std::path::Path;

fn main() {
let args: Vec<String> = std::env::args().collect();
if args.len() < 2 {
eprintln!("Usage: cargo run --bin new_day <daynum>");
return;
}

let day = &args[1];
let filename = format!("src/days/day{day}.rs", day = day);
let inputfile = format!("inputs/day{day}.txt", day = day);
let test_inputfile = format!("inputs/day{day}_test.txt", day = day);

if Path::new(&filename).exists() {
eprintln!("Day {} already exists", day);
return;
}

let template = format!(
"use std::fs;

pub fn run(test: bool) {{
let input_file = if test {{ \"inputs/day{day}_test.txt\" }} else {{ \"inputs/day{day}.txt\" }};
let input = fs::read_to_string(input_file).expect(\"Missing input file\");

let result = solve(&input);
println!(\"Day {day}: {{}}\", result);
}}

fn solve(input: &str) -> i32 {{
// TODO: implement
0
}}
", day = day);

// Skapa Rust-fil för dagen
fs::write(&filename, template).expect("Failed to write day file");

// Skapa inputfiler (tomma)
fs::File::create(&inputfile).expect("Failed to create input file");
fs::File::create(&test_inputfile).expect("Failed to create test input file");

// Uppdatera mod.rs
let modfile = "src/days/mod.rs";
let mut content = fs::read_to_string(modfile).expect("Failed to read mod.rs");
let module_line = format!("pub mod day{};\n", day);
if !content.contains(&module_line) {
content.push_str(&module_line);
fs::write(modfile, content).expect("Failed to update mod.rs");
}

println!("Created day {} with test input!", day);
}