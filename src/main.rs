mod days;
use days::*;

fn main() {
let args: Vec<String> = std::env::args().collect();

if args.len() < 2 {
println!("Usage: cargo run -- <day>");
return;
}

match args[1].as_str() {
"1" => day1::run(args[2] == "test"),
"2" => day2::run(args[2] == "test"),
"3" => day3::run(args[2] == "test"),
"4" => day4::run(args[2] == "test"),
_ => println!("Day not implemented"),
}
}