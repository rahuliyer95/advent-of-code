use anyhow::Result;
use clap::Parser;
use std::cmp::min;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 4")]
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

fn equals(left: &mut [u8], right: &[u8]) -> bool {
    for (i, c) in right.iter().enumerate() {
        if left[i] == right[i] || right[i] == b'?' {
            continue;
        }
        if left[i] == b'?' {
            left[i] = *c;
            continue;
        }
        return false;
    }
    true
}

fn solve_one_line(line: &str) -> usize {
    let line = line.as_bytes();
    let mut left: Vec<u8> = Vec::with_capacity(line.len());
    for step_size in 1..line.len() {
        left.clear();
        left.extend_from_slice(&line[0..step_size]);
        if (step_size..line.len())
            .step_by(step_size)
            .all(|i| equals(&mut left, &line[i..min(i + step_size, line.len())]))
        {
            return step_size;
        }
    }
    line.len()
}

fn solve<R: BufRead>(reader: R) -> Result<(i32, i32)> {
    let lines = reader
        .lines()
        .map_while(Result::ok)
        .collect::<Vec<String>>();
    let task1 = lines.iter().fold(0, |acc, line| acc + solve_one_line(line)) as i32;
    let task2 = solve_one_line(&lines.join("")) as i32;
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
            "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???",
            "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r"
        },
        expected = {
            (16, 29),
            (31, 16)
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
