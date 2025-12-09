use std::fs;

pub fn run(test: bool) {
    let input_file = if test { "inputs/day4_test.txt" } else { "inputs/day4.txt" };
    let input = fs::read_to_string(input_file).expect("Missing input file");

    let result = solve(&input);
    println!("Day 4: {}", result);
}

// Pad the grid with a border of zeros
fn pad_grid(grid: &Vec<Vec<i32>>, pad_value: i32) -> Vec<Vec<i32>> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut new_grid = Vec::with_capacity(rows + 2);

    new_grid.push(vec![pad_value; cols + 2]);
    for row in grid {
        let mut new_row = Vec::with_capacity(cols + 2);
        new_row.push(pad_value);
        new_row.extend_from_slice(row);
        new_row.push(pad_value);
        new_grid.push(new_row);
    }
    new_grid.push(vec![pad_value; cols + 2]);
    new_grid
}

// Count neighbors for each cell
fn count_neighbors(grid: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut neighbors = vec![vec![0; cols]; rows];

    for i in 1..rows-1 {
        for j in 1..cols-1 {
            let mut count = 0;
            for di in -1..=1 {
                for dj in -1..=1 {
                    if di == 0 && dj == 0 { continue; }
                    if grid[(i as isize + di) as usize][(j as isize + dj) as usize] == 1 {
                        count += 1;
                    }
                }
            }
            neighbors[i][j] = count;
        }
    }

    neighbors
}

fn solve(input: &str) -> i32 {
    let mut grid: Vec<Vec<i32>> = input.lines()
        .map(|line| line.chars().map(|c| (c == '@') as i32).collect())
        .collect();

    grid = pad_grid(&grid, 0);

    let mut total_removed = 0;

    loop {
        let neighbors = count_neighbors(&grid);
        let mut any_removed = false;

        // Collect positions to remove this iteration
        let mut to_remove = Vec::new();
        for i in 1..grid.len()-1 {
            for j in 1..grid[0].len()-1 {
                if grid[i][j] == 1 && neighbors[i][j] < 4 {
                    to_remove.push((i,j));
                }
            }
        }

        if to_remove.is_empty() {
            break;
        }

        for (i,j) in to_remove {
            grid[i][j] = 0;
            total_removed += 1;
            any_removed = true;
        }

        if !any_removed { break; }
    }

    total_removed
}
