use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 3")]
struct Options {
    /// Path to input file
    #[arg(long, value_parser=validate_file)]
    pub input_file: PathBuf,
}

fn validate_file(file: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(file);
    if path.exists() && path.is_file() {
        Ok(path)
    } else {
        Err(format!("'{}' is not a valid file", file))
    }
}

fn tree_at(grid: &[Vec<bool>], r: isize, c: isize) -> bool {
    r >= 0 && c >= 0 && grid.get(r as usize).and_then(|row| row.get(c as usize)) == Some(&true)
}

fn solve<R: BufRead>(reader: R) -> Result<(i32, i32)> {
    let mut task1 = 0i32;
    let mut task2 = 0i32;
    let grid = reader
        .lines()
        .map_while(Result::ok)
        .map(|c| c.chars().map(|c| c == '#').collect())
        .collect::<Vec<Vec<bool>>>();
    for i in 0..grid.len() {
        for tl_j in 0..grid[0].len() {
            if !grid[i][tl_j] {
                continue;
            }
            for tr_j in tl_j + 1..grid[i].len() {
                if !grid[i][tr_j] {
                    continue;
                }
                let d = tr_j - tl_j;
                if i + d < grid.len() && grid[i + d][tl_j] && grid[i + d][tr_j] {
                    task1 += 1;
                }
            }
        }
    }
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if !grid[i][j] {
                continue;
            }
            for x in 0..grid.len() {
                for y in 0..grid[x].len() {
                    if !grid[x][y] || (x == i && y == j) {
                        continue;
                    }
                    let (i, j, x, y) = (i as isize, j as isize, x as isize, y as isize);
                    if tree_at(&grid, i + y - j, j + i - x) && tree_at(&grid, x + y - j, y + i - x)
                    {
                        task2 += 1;
                    }
                }
            }
        }
    }
    Ok((task1, task2 / 4))
}

fn main() -> Result<()> {
    let opts = Options::parse();
    let file = File::open(opts.input_file)?;
    let reader = BufReader::new(&file);
    let (task1, task2) = solve(reader)?;
    println!("Task 1: {}", task1);
    println!("Task 2: {}", task2);
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;
    use std::io::Cursor;

    #[parameterized(
        test_case = {
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            "#####\n#####\n#####\n#####\n#####"
        },
        expected = {
            (1, 1),
            (1, 1),
            (30, 50)
        },
    )]
    fn test_solve(test_case: &str, expected: (i32, i32)) -> Result<()> {
        let (expected_task1, expected_task2) = expected;
        let input = Cursor::new(test_case);
        let (task1, task2) = solve(input)?;
        assert_eq!(expected_task1, task1, "Task 1");
        assert_eq!(expected_task2, task2, "Task 2");
        Ok(())
    }
}
