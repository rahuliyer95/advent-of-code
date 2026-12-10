use anyhow::Result;
use clap::Parser;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 10")]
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

fn solve_grid(grid: &[u8], n: usize) -> (u64, u64) {
    let mut q: VecDeque<_> = (0..grid.len()).filter(|&i| grid[i] == b'S').collect();
    let mut distance: Vec<u64> = grid
        .iter()
        .map(|&c| if c == b'S' { 0 } else { u64::MAX })
        .collect();
    // Every robot can only reach exactly one shelter. Simple BFS walking backwards from shelter
    // will give us the minimum distance to each robot. It will also give minimum distance from
    // shelter to each walkable position which will be useful for A* search for task2.
    while let Some(i) = q.pop_front() {
        for i_ in [i + 1, i - 1, i + n, i - n] {
            if distance[i_] != u64::MAX {
                continue;
            }
            if grid[i_] == b'.' || grid[i_] == b'@' {
                q.push_back(i_);
                distance[i_] = distance[i] + 1;
            }
        }
    }
    let robots: Rc<[usize]> = (0..grid.len()).filter(|&i| grid[i] == b'@').collect();
    let task1 = robots.iter().map(|&i| distance[i]).sum();
    // A* search over the positions of all robots together, since every instruction moves all of
    // them at once. Each state is scored with f = g + h where g is the number of instructions
    // broadcast so far and h is the distance of the farthest robot from its shelter. A single
    // instruction moves a robot by at most one tile, so h never overestimates the instructions
    // left and the first state popped with every robot on a shelter has the minimum g.
    let mut task2 = 1;
    // MinHeap<(f, g, robot positions)>, ties on f prefer the larger g as it is closer to done.
    let mut heap: BinaryHeap<(Reverse<u64>, u64, Rc<[usize]>)> = BinaryHeap::from([(
        Reverse(robots.iter().map(|&i| distance[i]).max().unwrap_or(0)),
        0,
        robots.clone(),
    )]);
    // Different instruction sequences can lead to the same positions, only keep the cheapest.
    let mut best_g: HashMap<Rc<[usize]>, u64> = HashMap::from([(robots, 0)]);
    while let Some((Reverse(_), g, state)) = heap.pop() {
        if state.iter().all(|&i| grid[i] == b'S') {
            task2 = g;
            break;
        }
        // A heap entry can't be updated in place, so a cheaper path to the same positions pushes
        // a new entry. Skip the outdated copy when it gets popped later.
        if g > best_g[&state] {
            continue;
        }
        for di in [1, -1, n as isize, -(n as isize)] {
            let mut next_state = Vec::with_capacity(state.len());
            for &i in state.iter() {
                let i_ = (i as isize + di) as usize;
                if grid[i_] == b'#' {
                    next_state.push(i);
                } else {
                    next_state.push(i_);
                }
            }
            let g_ = g + 1;
            if g_ < *best_g.get(next_state.as_slice()).unwrap_or(&u64::MAX) {
                let next_state: Rc<[usize]> = Rc::from(next_state);
                best_g.insert(next_state.clone(), g_);
                // Try to move the the farthest robot closer.
                let h = next_state.iter().map(|&i| distance[i]).max().unwrap_or(0);
                heap.push((Reverse(g_ + h), g_, next_state));
            }
        }
    }
    (task1, task2)
}

fn solve<R: BufRead>(mut reader: R) -> Result<(u64, u64)> {
    let mut line = String::new();
    // number of columns
    let mut n = 0usize;
    let mut grid: Vec<u8> = vec![];
    let mut task1 = 1;
    let mut task2 = 1;
    while let Ok(num_bytes) = reader.read_line(&mut line) {
        let bytes = line.trim().as_bytes();
        if n == 0 {
            n = bytes.len();
        }
        grid.extend(bytes);
        if bytes.is_empty() && !grid.is_empty() {
            let (min_steps_task1, min_steps_task2) = solve_grid(&grid, n);
            task1 *= min_steps_task1;
            task2 *= min_steps_task2;
            grid.clear();
            n = 0;
        }
        line.clear();
        if num_bytes == 0 {
            break;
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
            "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################\n\n#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n########################\n\n#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################",
        },
        expected = {
            (48384, 11424),
        },
    )]
    fn test_solve(test_case: &str, expected: (u64, u64)) -> Result<()> {
        let (expected_task1, expected_task2) = expected;
        let input = Cursor::new(test_case);
        let (task1, task2) = solve(input)?;
        assert_eq!(expected_task1, task1, "Task 1");
        assert_eq!(expected_task2, task2, "Task 2");
        Ok(())
    }
}
