use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::hash::Hash;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;

    solve(&input);

    Ok(())
}

fn solve(input: &Vec<(usize, Vec<usize>)>) {
    let mut node_to_connections: HashMap<usize, Vec<usize>> = HashMap::new();

    for (node, connections) in input {
        node_to_connections.entry(*node).or_default();

        for &other in connections {
            node_to_connections.entry(*node).or_default().push(other);
            node_to_connections.entry(other).or_default().push(*node);
        }
    }

    println!("node_to_connections: {:?}", node_to_connections);

    let map = solve_h(input,
                                          &node_to_connections,
                                          HashMap::new() ).unwrap();

    println!("map: {:?}", map);

    let minx = map.values().map(|x| x.x).min().unwrap();
    let miny = map.values().map(|x| x.y).min().unwrap();
    let max_x = map.values().map(|x| x.x).max().unwrap();
    let max_y = map.values().map(|x| x.y).max().unwrap();

    let middle_x = ((max_x - minx) / 2) + minx;
    let middle_y = ((max_y - miny) / 2) + miny;

    let ll =  Point::new(minx, max_y);
    let ur =  Point::new(max_x, miny);
    let mid =  Point::new(middle_x, middle_y);

    println!("ll: {:?}, ur: {:?}, mid: {:?}", ll, ur, mid);

    let center =
        map.iter().find(|(k, point)| { point.x == middle_x
                                                          && point.y == middle_y } ).unwrap();

    println!("{:?} is the ID of the light which is exactly in the middle of the grid", center.0);

}

// 645 TOO low.

fn solve_h(
    input: &Vec<(usize, Vec<usize>)>,
    node_to_connections: &HashMap<usize, Vec<usize>>,
    mut node_placements: HashMap<usize, Point>,
) -> Option<HashMap<usize, Point>> {
    // Prefer the unplaced node with the most already placed neighbours.
    let next_node = node_to_connections
        .keys()
        .copied()
        .filter(|node| !node_placements.contains_key(node))
        .max_by_key(|node| {
            node_to_connections[node]
                .iter()
                .filter(|n| node_placements.contains_key(*n))
                .count()
        });

    // All nodes have been placed. Validate all required connections.
    let Some(next_node) = next_node else {
        let valid = node_to_connections.iter().all(|(node, connections)| {
            let p = &node_placements[node];

            connections.iter().all(|other| {
                let q = &node_placements[other];

                p.x.abs_diff(q.x) + p.y.abs_diff(q.y) == 1
            })
        });

        return valid.then_some(node_placements);
    };

    // Place the first node at the origin.
    if node_placements.is_empty() {
        node_placements.insert(next_node, Point::new(0, 0));

        return solve_h(input, node_to_connections, node_placements);
    }

    let populated_points: HashSet<&Point> =
        node_placements.values().collect();

    let placed_neighbours: Vec<&Point> = node_to_connections[&next_node]
        .iter()
        .filter_map(|node| node_placements.get(node))
        .collect();

    // Generate candidates adjacent to ALL already placed neighbours.
    let candidate_points: Vec<Point> = placed_neighbours.first()?
        .neighbours()
        .filter(|p| !populated_points.contains(p))
        .filter(|p| {
            placed_neighbours.iter().all(|other| {
                p.x.abs_diff(other.x) + p.y.abs_diff(other.y) == 1
            })
        })
        .collect();

    // Recursively try all candidate positions.
    for candidate in candidate_points {
        node_placements.insert(next_node, candidate);

        if let Some(result) = solve_h(
            input,
            node_to_connections,
            node_placements.clone(),
        ) {
            return Some(result);
        }

        node_placements.remove(&next_node);
    }

    None
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct Point {
    x: i32,
    y: i32
}

impl Point {
    fn new(x: i32, y: i32) -> Point {
        Point { x: x, y: y }
    }

    fn add(&self, other: &Point) -> Self {
        Point { x: self.x + other.x, y: self.y + other.y  }
    }

    fn neighbours(&self) -> impl Iterator<Item = Point>+  '_  {
        let dxdys =
            vec![
                Point::new(-1, 0),
                Point::new(1, 0),
                Point::new(0, -1),
                Point::new(0, 1),
            ];

        dxdys.into_iter().map(move |p| self.add(&p))
    }
}

fn read_input(filename: &String) -> io::Result<Vec<(usize, Vec<usize>)>> {
    let file_in = File::open(filename)?;
    Ok(
        BufReader::new(file_in).lines().map(|x|parse(&x.unwrap())  ).collect()
    )
}

fn parse(line: &str) -> (usize, Vec<usize>) {
    let (left, right) = line.split_once('-').unwrap();

    let left = left.trim().parse::<usize>().unwrap();

    let right = right.split(',')
        .map(|s| s.trim().parse::<usize>().unwrap())
        .collect::<Vec<usize>>();

    (left, right)
}

