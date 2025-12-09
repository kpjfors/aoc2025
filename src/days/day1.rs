use std::{fs};

pub fn run(test: bool) {
let input_file = if test { "inputs/day1_test.txt" } else { "inputs/day1.txt" };
let input = fs::read_to_string(input_file).expect("Missing input file");

let result = solve(&input);
println!("Day 1: {}", result);
}

fn solve(input: &str) -> i32 {
    let start: i32 = 50;
    let mut curr: i32 = start;
    let mut dir: i32 = 0;
    let mut tot: i32 = 0;

    input.lines().for_each(|line: &str| {
    if line.chars().next() == Some('L'){
        dir = -1;
    }
    else{
        dir = 1;
    }
    let mut cross_0: i32 = 0;
    let dist: i32 = line[1..].parse().expect("Invalid number");
    let rounds: i32 = dist/100;
    let rem: i32 = dist % 100;
    if curr != 0 && (curr+dir*rem > 100 || curr+dir*rem < 0){
        cross_0 = 1
    }
    curr += dir*rem;
    curr = (curr+100)%100;
    if curr==0{
        tot+=1;
    }
    tot+=rounds+cross_0
}
);
tot
}
