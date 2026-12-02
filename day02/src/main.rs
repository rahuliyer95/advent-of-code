use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

const fn position_map(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color!"),
    }
}

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 2")]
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

fn solve<R: BufRead>(mut reader: R) -> Result<(i32, i32)> {
    let mut pos = 0;
    let mut task1 = 0i32;
    let mut task2 = 0i32;
    let mut counter: [i16; 6] = [0, 0, 0, 0, 0, 0];
    let mut input = String::new();
    reader.read_line(&mut input)?;
    let input = input.trim_end();
    for c in input.chars() {
        let new_pos = position_map(c);
        counter[new_pos] += 1;
        if pos < new_pos {
            task1 += (new_pos - pos) as i32;
        } else {
            task1 += (new_pos + 6 - pos) as i32;
        }
        pos = new_pos;
    }
    pos = 0;
    for _ in 0..input.len() {
        for new_pos in (pos..=pos + 6).rev() {
            let idx = new_pos % 6;
            if counter[idx] > 0 {
                if pos < new_pos {
                    task2 += (new_pos - pos) as i32;
                } else {
                    task2 += (new_pos + 6 - pos) as i32;
                }
                counter[idx] -= 1;
                pos = new_pos % 6;
                break;
            }
        }
    }
    Ok((task1, task2))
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
            "obbvb",
            "roygbv",
            "vbgyor",
            "vvvvvv",
            "rybryb",
            "vrvbvg",
            "groovyyoyo",
            "roygbvroygbvroygbv"
        },
        expected = {
            (16, 25),
            (11, 31),
            (30, 31),
            (35, 35),
            (16, 32),
            (21, 33),
            (37, 55),
            (23, 103)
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
