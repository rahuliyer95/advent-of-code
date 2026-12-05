use anyhow::Result;
use clap::Parser;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 5")]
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

#[derive(Debug)]
enum Button {
    Digit(u8),
    Multiply(u8),
    Divide(u8),
    Transform(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, num: i32) -> i32 {
        match self {
            Button::Backspace => num / 10,
            Button::Octal => format!("{:o}", num).parse().expect("Invalid number"),
            Button::Digit(d) => num * 10 + i32::from(*d),
            Button::Multiply(d) => num * i32::from(*d),
            Button::Divide(d) => num / i32::from(*d),
            Button::Transform(a, b) => num
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("Invalid number"),
        }
    }
}

impl FromIterator<u8> for Button {
    fn from_iter<I: IntoIterator<Item = u8>>(iter: I) -> Self {
        let mut iter = iter.into_iter();
        match iter.next().unwrap() {
            b'o' => Button::Octal,
            b'b' => Button::Backspace,
            b'*' => Button::Multiply(iter.next().unwrap() - b'0'),
            b'/' => Button::Divide(iter.next().unwrap() - b'0'),
            d => match iter.nth(2) {
                Some(d2) => Button::Transform(d - b'0', d2 - b'0'),
                None => Button::Digit(d - b'0'),
            },
        }
    }
}

fn solve<R: BufRead>(mut reader: R) -> Result<(i64, i64)> {
    let mut task1 = 0i64;
    let mut task2 = 0i64;
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let buttons = line
        .trim()
        .split(" ")
        .map(|op| op.bytes().skip(1).take(op.len() - 2))
        .map(Button::from_iter)
        .collect::<Vec<Button>>();
    let mut seen = HashSet::from([0]);
    (0..buttons.len())
        .flat_map(|i| (0..buttons.len()).map(move |j| (i, j)))
        .flat_map(|(i, j)| (0..buttons.len()).map(move |k| [i, j, k]))
        .for_each(|buttons_pressed| {
            let mut num = 0i32;
            for i in buttons_pressed {
                num = buttons[i].apply(num);
                if !seen.contains(&num) {
                    seen.insert(num);
                    task1 += i64::from(num);
                }
            }
        });
    seen.clear();
    seen.insert(0);
    solve_task2(0, &mut task2, &buttons, &mut seen);
    Ok((task1, task2))
}

fn solve_task2(num: i32, task2: &mut i64, buttons: &[Button], seen: &mut HashSet<i32>) {
    for i in 0..buttons.len() {
        let new_num = buttons[i].apply(num);
        if new_num == num || new_num >= 10_000 || seen.contains(&new_num) {
            continue;
        }
        seen.insert(new_num);
        *task2 += i64::from(new_num);
        solve_task2(new_num, task2, buttons, seen);
    }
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
            "[9] [*9] [/2] [1->9] [oct] [bksp]",
        },
        expected = {
            (4268, 35332647),
        },
    )]
    fn test_solve(test_case: &str, expected: (i64, i64)) -> Result<()> {
        let (expected_task1, expected_task2) = expected;
        let input = Cursor::new(test_case);
        let (task1, task2) = solve(input)?;
        assert_eq!(expected_task1, task1, "Task 1");
        assert_eq!(expected_task2, task2, "Task 2");
        Ok(())
    }
}
