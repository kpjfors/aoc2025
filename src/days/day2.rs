use std::fs;
use std::collections::HashSet;
pub fn run(test: bool) {
let input_file = if test { "inputs/day2_test.txt" } else { "inputs/day2.txt" };
let input = fs::read_to_string(input_file).expect("Missing input file");

let result = solve(&input);
println!("Day 2: {}", result);
}

fn solve(input: &str) -> i64 {
    let mut tot: i64 = 0;
    let mut found: HashSet<i64> = HashSet::new();
    for range in input.split(',') {
        let range = range.trim();
        println!("range = {range}");
        let (a, b): (&str, &str) = range.split_once('-').expect("Missing '-' in range");
        let start: i64 = a.parse().unwrap();
        let stop: i64 = b.parse().unwrap();
        //println!("start = {start}, stop = {stop}");
        for n in start..=stop{
            let n_str: String = n.to_string();
            let max_len = n_str.len()/2;
            // print!("n {} max_str_len {} | ", n, max_len);
            for l in 0..max_len{
                let left = &n_str[..max_len-l];
                for i in 1..=(n_str.len()/(max_len-l)){
                if left.repeat(i as usize) == n_str{
                    //println!("FOUND {} ", n_str);
                    found.insert(n);
                    }
                    }
            }
            }
        
        }
        tot += found.iter().sum::<i64>();
        for f in &found{
            println!("{f}");
        } 
tot
}   