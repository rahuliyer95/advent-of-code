use anyhow::{Context, Result};
use clap::Parser;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 8")]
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

const START_TASK2: i64 = 100000000000000;

fn char_at(seed: &[u8], mut idx: i64) -> u8 {
    // let's take ` abcde` as example len=6 (seed[0] is a pad so indices are 1-indexed)
    // step 1: `idx=1` gets inserted at 6 (len)
    // step 2: `idx=2, idx=3` gets inserted at (8, 7) (len + 1, len)
    // with this we can formalize it as
    // step `k` copies `idx=[k, 2k)` to `[len,len + k)` in reverse order, `len` being the length
    // before the step. The length after step `k` is `n + k * (k + 1) / 2` and after step `k - 1`
    // is `n + k * (k - 1) / 2`. Our objective is to find the block `k` where the input `idx`
    // fits i.e satisfy `n + k * (k - 1) / 2 <= idx < n + k * (k + 1) / 2`.
    // To solve `idx < n + k * (k + 1) / 2` we rewrite the equation as
    // k ^ 2 + k - 2 * (idx - n) > 0
    // roots of this equation are given by `(-b +- sqrt(b^2 - 4 * a * c)) / (2 * a)`
    // plugging in we get (we only need the positive root because indices are always > 0)
    // k = `(-1 + sqrt(1 - 8 * (idx - n)) / 2`
    let n = seed.len() as i64;
    while idx >= n {
        // we need `+ 1` to compensate for `isqrt` flooring the values.
        let k = ((-1 + (1 + 8 * (idx - n)).isqrt()) / 2) + 1;
        // block `k` is written at `[len, len + k)` where `len = n + (k - 1) * k / 2`
        // and it is a reverse copy of `[k, 2 * k - 1]` i.e `len` <- `2k - 1`, `len + 1` <- `2k - 2`
        // ... `len + k - 1` <- `k` as dest goes up by 1 the source goes down by 1 so `dest + source`
        // is constant. `dest + source = len + 2k - 1` => `source = len + 2k - 1 - dest`
        // for ` abcde` idx=9 gives k=3, len=9, source = 9 + 5 - 9 = 5 (`e`)
        idx = n + (k - 1) * k / 2 + 2 * k - 1 - idx;
    }
    seed[idx as usize]
}

fn solve<R: BufRead>(mut reader: R) -> Result<(String, String)> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let seed: Vec<u8> = line
        .split_once(':')
        .context("Line is missing ':'")?
        .1
        // seed[0] is a pad, so seed[1..] is the real seed and 1-indexed which is why only `trim_end`
        .trim_end()
        .bytes()
        .collect();
    line.clear();
    reader.read_line(&mut line)?;
    let password_start: i64 = line
        .split_once(':')
        .context("Line is missing ':'")?
        .1
        .trim()
        .parse()
        .context("Invalid password start")?;
    line.clear();
    reader.read_line(&mut line)?;
    let password_length: i64 = line
        .split_once(':')
        .context("Line is missing ':'")?
        .1
        .trim()
        .parse()
        .context("Invalid password length")?;
    let task1 = String::from_utf8(
        (0..password_length)
            .map(|idx| char_at(&seed, password_start + idx))
            .collect(),
    )?;
    let task2 = String::from_utf8(
        (0..password_length)
            .map(|idx| char_at(&seed, password_start + START_TASK2 + idx))
            .collect(),
    )?;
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
            "Seed: abcde\nPassword start: 60\nPassword length: 8",
        },
        expected = {
            ("dceacbed", "edebcaac"),
        },
    )]
    fn test_solve(test_case: &str, expected: (&str, &str)) -> Result<()> {
        let (expected_task1, expected_task2) = expected;
        let input = Cursor::new(test_case);
        let (task1, task2) = solve(input)?;
        assert_eq!(expected_task1, &task1, "Task 1");
        assert_eq!(expected_task2, &task2, "Task 2");
        Ok(())
    }
}
