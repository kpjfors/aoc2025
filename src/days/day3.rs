use std::fs;
pub fn run(test: bool) {
let input_file = if test { "inputs/day3_test.txt" } else { "inputs/day3.txt" };
let input = fs::read_to_string(input_file).expect("Missing input file");

let result = solve(&input);
println!("Day 3: {}", result);
}

fn solve(input: &str) -> i64 {
    let mut tot: i64 = 0;
    let n_batteries = 12;
    for bank in input.lines() {
        let bank = bank.trim();
        println!("bank {}", bank);

        let digits: Vec<i32> = bank.chars().map(|c| c.to_digit(10).unwrap() as i32).collect();

        let mut max_digits: Vec<i32> = Vec::new();
        let mut idx: Vec<usize> = Vec::new();
        let mut start_idx = 0;

        
        for _ in 0..n_batteries {
            let mut c_max = -1;
            let mut c_idx = start_idx;

            for i in start_idx..digits.len() - (n_batteries - max_digits.len() - 1) {
                if digits[i] > c_max {
                    c_max = digits[i];
                    c_idx = i;
                }
            }

            max_digits.push(c_max);
            idx.push(c_idx);
            start_idx = c_idx + 1;
        }

        for n in &max_digits {
            print!("{}", n);
        }
        print!("\n");

        let mut joltage: i64 = 0;
        for d in max_digits {
            joltage = joltage * 10 + d as i64;
}
tot += joltage;
    }

    tot
}