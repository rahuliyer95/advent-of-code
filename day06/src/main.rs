use anyhow::Result;
use clap::Parser;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, long_about = "Advent of Code 2026 - Day 6")]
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

type Anchors = [(Node, Coordinates); 3];

type Coordinates = (i16, i16);

type Graph = HashMap<Node, HashSet<Node>>;

type Node = u16;

fn bfs<'a>(graph: &'a Graph, src: &'a Node) -> HashMap<&'a Node, i16> {
    let mut dist = HashMap::from([(src, 0)]);
    let mut q = VecDeque::from([src]);
    while let Some(u) = q.pop_front() {
        for v in &graph[u] {
            if !dist.contains_key(&v) {
                dist.insert(v, dist[u] + 1);
                q.push_back(v);
            }
        }
    }
    dist
}

fn solve<R: BufRead>(reader: R, anchors: Anchors, target: u16) -> Result<(Node, Coordinates)> {
    let mut graph = Graph::new();
    reader.lines().map_while(Result::ok).for_each(|ref line| {
        let mut bytes = line.as_bytes().iter().peekable();
        let u = bytes
            .by_ref()
            .take_while(|&&c| c != b'-')
            .fold(0u16, |acc, d| acc * 10 + u16::from(d - b'0'));
        while bytes.peek().is_some() {
            let v = bytes
                .by_ref()
                .take_while(|&&c| c != b',')
                .fold(0u16, |acc, d| acc * 10 + u16::from(d - b'0'));
            graph.entry(u).or_default().insert(v);
            graph.entry(v).or_default().insert(u);
        }
    });
    let mut seen: HashSet<&u16> = HashSet::new();
    let mut q = graph
        .iter()
        .filter_map(|(u, edges)| {
            if edges.len() < 4 {
                seen.insert(u);
                Some((u, 0))
            } else {
                None
            }
        })
        .collect::<VecDeque<_>>();
    let mut max_distance = u16::MIN;
    let mut task1 = &0;
    while let Some((u, d)) = q.pop_front() {
        if d > max_distance {
            max_distance = d;
            task1 = u;
        }
        for v in &graph[u] {
            if seen.insert(v) {
                q.push_back((v, d + 1));
            }
        }
    }
    // Task 2 never builds the grid. (x, y) is a light's final position, in the same frame as
    // the anchors. Lights with equal x + y lie on one diagonal, and lights with equal y - x lie
    // on the other, so the two values pin a light down: x = ((x + y) - (y - x)) / 2 and
    // y = ((x + y) + (y - x)) / 2. BFS from the right two corners measures exactly those sums.

    // Step 1: in a grid, BFS distance from a corner at (cx, cy) to a light at (x, y) is the
    // Manhattan distance |x - cx| + |y - cy|. From a corner every light lies on the same side,
    // so the abs() drops out:
    // - from the corner with the smallest x + y, distance = x + y + c
    // - from the corner with the smallest y - x, distance = y - x + c
    // c is a different constant for each corner. sx and sy are signs (+1 or -1) that pick the
    // sum: (1, 1) means x + y and (-1, 1) means y - x. In general, from the corner that minimises
    // sx * x + sy * y, distance = sx * x + sy * y + c.
    let corners = graph
        .iter()
        .filter(|(_, e)| e.len() == 2)
        .map(|(k, _)| bfs(&graph, k))
        .collect::<Vec<_>>();
    // Step 2: we don't know which of the 4 corners minimises sx * x + sy * y, but the anchors tell
    // us. For the right corner, distance - (sx * x + sy * y) equals c at every anchor. For a wrong
    // corner it varies, because that corner measures a different sum. A wrong corner could only
    // match if all three anchors had the same x, y, x + y or y - x.
    let corner = |(sx, sy): Coordinates| {
        corners
            .iter()
            .find(|d| {
                anchors
                    .iter()
                    .map(|(a, (x, y))| d[a] - sx * x - sy * y)
                    .collect::<HashSet<_>>()
                    .len()
                    == 1
            })
            .expect("anchors don't fix the orientation")
    };
    let (p, q) = (corner((1, 1)), corner((-1, 1)));
    // Step 3: p[v] = x + y + c1 and q[v] = y - x + c2. Subtracting anchor 1's distances cancels
    // the unknown constants:
    //   dp = (x + y) - (x1 + y1)
    //   dq = (y - x) - (y1 - x1)
    // Adding gives dp + dq = 2 (y - y1) and subtracting gives dp - dq = 2 (x - x1), so the
    // division by 2 is always exact.
    let (id, (x, y)) = anchors[0];
    let (dp, dq) = (p[&target] - p[&id], q[&target] - q[&id]);
    let task2 = (x + (dp - dq) / 2, y + (dp + dq) / 2);
    Ok((*task1, task2))
}

fn main() -> Result<()> {
    let opts = Options::parse();
    let file = File::open(opts.input_file)?;
    let reader = BufReader::new(&file);
    let (task1, task2) = solve(reader, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)?;
    println!("Task 1: {}", task1);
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
            (
                "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3",
                [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
                7
            )
        },
        expected = {
            (6, (12, 22))
        },
    )]
    fn test_solve(test_case: (&str, Anchors, Node), expected: (Node, Coordinates)) -> Result<()> {
        let (expected_task1, expected_task2) = expected;
        let (input, anchors, target) = test_case;
        let input = Cursor::new(input);
        let (task1, task2) = solve(input, anchors, target)?;
        assert_eq!(expected_task1, task1, "Task 1");
        assert_eq!(expected_task2, task2, "Task 2");
        Ok(())
    }
}
