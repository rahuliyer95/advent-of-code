use anyhow::Result;
use clap::Parser;
use nalgebra::{DMatrix, DVector};
use regex::Regex;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::LazyLock;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 7")]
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

static AT_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?<loc>\w+) is at (?<x>[+-]?\d+),(?<y>[+-]?\d+)$").unwrap());

static FROM_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<loc>\w+) is (?<x>[+-]?\d+),(?<y>[+-]?\d+) from (?<dest>\w+)$").unwrap()
});

static BETWEEN_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?<loc>\w+) is between (?<x>\w+) and (?<y>\w+)$").unwrap());

type Location = (i32, i32);

#[derive(Debug)]
enum Instruction<'a> {
    At(&'a str, Location),
    From(&'a str, Location, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> From<&'a str> for Instruction<'a> {
    fn from(value: &'a str) -> Self {
        if let Some(m) = AT_LINE.captures(value) {
            Self::At(
                m.name("loc").expect("Name should be present").as_str(),
                (
                    m.name("x")
                        .expect("x coordinate should be present")
                        .as_str()
                        .parse()
                        .expect("Invalid x coordinate"),
                    m.name("y")
                        .expect("y coordinate should be present")
                        .as_str()
                        .parse()
                        .expect("Invalid y coordinate"),
                ),
            )
        } else if let Some(m) = FROM_LINE.captures(value) {
            Self::From(
                m.name("loc").expect("Name should be present").as_str(),
                (
                    m.name("x")
                        .expect("x coordinate should be present")
                        .as_str()
                        .parse()
                        .expect("Invalid x coordinate"),
                    m.name("y")
                        .expect("y coordinate should be present")
                        .as_str()
                        .parse()
                        .expect("Invalid y coordinate"),
                ),
                m.name("dest")
                    .expect("Destination should be present")
                    .as_str(),
            )
        } else if let Some(m) = BETWEEN_LINE.captures(value) {
            Self::Between(
                m.name("loc").expect("Name should be present").as_str(),
                m.name("x").expect("x should be present").as_str(),
                m.name("y").expect("y should be present").as_str(),
            )
        } else {
            panic!("Invalid line {:?}", value);
        }
    }
}

fn solve<R: BufRead>(mut reader: R) -> Result<(Location, Location)> {
    let mut input = String::new();
    reader.read_to_string(&mut input)?;
    let instructions: Vec<_> = input.lines().map(Instruction::from).collect();
    // Treat every name as an unknown point and every line as an equation about those points.
    // Each name gets a column number so it has a fixed place in the matrix below.
    let mut var_col_idx: HashMap<&str, usize> = HashMap::new();
    for instruction in &instructions {
        let names: &[&str] = match instruction {
            Instruction::At(src, _) => &[src],
            Instruction::From(src, _, dest) => &[src, dest],
            Instruction::Between(src, x, y) => &[src, x, y],
        };
        for name in names {
            let n = var_col_idx.len();
            var_col_idx.entry(name).or_insert(n);
        }
    }
    // The coefficient matrix is the equations written as a table: one row per input line, one
    // column per name. A cell holds how many times that name counts on the left side of that
    // line's equation, and `rhs` holds the number on the right side. For example,
    // `SHOVEL is between F and C` becomes 2*SHOVEL - F - C = 0, so its row has 2 under SHOVEL,
    // -1 under F and under C, 0 everywhere else, and rhs 0.
    // x and y never mix, so both axes share this table and each gets its own rhs.
    let mut coefficients = DMatrix::<f64>::zeros(instructions.len(), var_col_idx.len());
    let mut rhs_x = DVector::<f64>::zeros(instructions.len());
    let mut rhs_y = DVector::<f64>::zeros(instructions.len());
    for (i, instruction) in instructions.iter().enumerate() {
        match instruction {
            // N = (x,y)
            Instruction::At(src, (x, y)) => {
                coefficients[(i, var_col_idx[src])] = 1.0;
                rhs_x[i] = f64::from(*x);
                rhs_y[i] = f64::from(*y);
            }
            // N = M + (dx,dy)  =>  N - M = (dx,dy)
            Instruction::From(src, (x, y), dest) => {
                coefficients[(i, var_col_idx[src])] = 1.0;
                // -= so a self-reference (`N is .. from N`) sums to 0 instead of overwriting
                coefficients[(i, var_col_idx[dest])] -= 1.0;
                rhs_x[i] = f64::from(*x);
                rhs_y[i] = f64::from(*y);
            }
            // N = (A + B) / 2  =>  2N - A - B = 0
            Instruction::Between(src, x, y) => {
                coefficients[(i, var_col_idx[src])] = 2.0;
                // -= so a repeated operand (`N is between A and A`) gives -2, not -1
                coefficients[(i, var_col_idx[x])] -= 1.0;
                coefficients[(i, var_col_idx[y])] -= 1.0;
            }
        }
    }
    // Solving means finding one value per column so that every row adds up to its rhs.
    // There are more names than independent equations, so some loosely connected names could
    // take many values, and a standard solver refuses a system without exactly one answer.
    // SVD (singular value decomposition) splits the table into the directions the equations
    // fix and the directions they leave free. `solve` computes the fixed part exactly and sets
    // every free direction to zero, giving the smallest solution that satisfies all equations.
    let svd = coefficients.svd(true, true);
    // A direction whose strength (singular value) is below 1e-9 counts as free.
    let sol_x = svd.solve(&rhs_x, 1e-9).map_err(anyhow::Error::msg)?;
    let sol_y = svd.solve(&rhs_y, 1e-9).map_err(anyhow::Error::msg)?;
    let task1 = (
        sol_x[var_col_idx["SHOVEL"]].round() as i32,
        sol_y[var_col_idx["SHOVEL"]].round() as i32,
    );
    let task2 = (
        sol_x[var_col_idx["X"]].round() as i32,
        sol_y[var_col_idx["X"]].round() as i32,
    );
    Ok((task1, task2))
}

fn main() -> Result<()> {
    let opts = Options::parse();
    let file = File::open(opts.input_file)?;
    let reader = BufReader::new(&file);
    let (task1, task2) = solve(reader)?;
    println!("Task 1: {:?}", task1);
    println!("Task 2: {:?}", task2);
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use parameterized::parameterized;
    use std::io::Cursor;

    #[parameterized(
        test_case = {
            "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B\nX is at 0,0",
        },
        expected = {
            ((10185, 13797), (0, 0)),
        },
    )]
    fn test_solve(test_case: &str, expected: (Location, Location)) -> Result<()> {
        let (expected_task1, expected_task2) = expected;
        let input = Cursor::new(test_case);
        let (task1, task2) = solve(input)?;
        assert_eq!(expected_task1, task1, "Task 1");
        assert_eq!(expected_task2, task2, "Task 2");
        Ok(())
    }
}
