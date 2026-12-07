use std::cmp::{max, min};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::hash::Hash;
use regex::Regex;
use std::sync::LazyLock;


fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;

    solve(&input);

    Ok(())
}

fn solve(input: &Vec<Position>) {
    let location_map: HashMap<String, Position> =
        input.iter()
             .map(|position| {
                    let name = match position {
                        Position::Direct(name, _) => name,
                        Position::RelativeToReference(name, _, _) => name,
                        Position::BetweenReference(name, _, _) => name,
                    };
                    (name.clone(), position.clone())
                  })
             .collect();

    let res: Point = do_solve("SHOVEL", &location_map);
    println!("{:?} are the coordinates of the SHOVEL", res);

    let res: Point = do_solve("X", &location_map);
    println!("{:?} are the coordinates of the X", res);
}

fn do_solve(item: &str,
            location_map: &HashMap<String, Position>) -> Point {


    let position = do_get_image_location(item, location_map);

    match position {
        Position::Direct(_, point) => {
            point.clone()
        }

        Position::RelativeToReference(_, reference, offset) => {
            do_solve(reference.as_str(), location_map).add(&offset)
        }

        Position::BetweenReference(_, reference1, reference2) => {
            let l = do_solve(reference1.as_str(), location_map);
            let r = do_solve(reference2.as_str(), location_map);

            let min_x = min(l.x, r.x);
            let min_y = min(l.y, r.y);

            let max_x = max(l.x, r.x);
            let max_y = max(l.y, r.y);

            let mid_dx =  (max_x - min_x) / 2;
            let mid_dy = (max_y - min_y) / 2;

            Point { x: min_x, y: min_y }.add(&Point { x: mid_dx, y: mid_dy })
        }
    }
}

fn do_get_image_location(item: &str,
                         location_map: &HashMap<String, Position>) -> Position {
    println!("Testing to find {}", item);

    let pos = location_map.get(item);
    if  pos.is_some() {
        return pos.unwrap().clone();
    }

    location_map.values()
        .find_map(|position| {
            match position {
                Position::Direct(_, _) => {
                    None
                },
                Position::RelativeToReference(original, name, post) => {
                    if name == item {
                        Some(Position::RelativeToReference(item.to_string(), original.clone(), post.invert()) )
                    } else {
                        None
                    }
                },
                Position::BetweenReference(name, l, r) => {
                    if l == item {
                        // let x1 = do_solve(name, location_map);
                        // let x2 =  do_solve(r, location_map);
                        //
                        // let min_x = min(x1.x, x2.x);
                        // let min_y = min(x1.y, x2.y);
                        //
                        // let max_x = max(x1.x, x2.x);
                        // let max_y = max(x1.y, x2.y);
                        //
                        // let dx = max_x - min_x;
                        // let dy = max_y - min_y;
                        //
                        // let new_pos : Point =  x1.add(& Point {x: -dx, y: -dy});
                        //
                        // return Some(Position::Direct(item.to_string(), new_pos))
                        return None
                    } else if {r == item} {

                        // let x1 = do_solve(name, location_map);
                        // let x2 =  do_solve(l, location_map);
                        //
                        // let min_x = min(x1.x, x2.x);
                        // let min_y = min(x1.y, x2.y);
                        //
                        // let max_x = max(x1.x, x2.x);
                        // let max_y = max(x1.y, x2.y);
                        //
                        // let dx = max_x - min_x;
                        // let dy = max_y - min_y;
                        //
                        // let new_pos : Point =  x1.add(& Point {x: dx, y: dy});
                        //
                        // return Some(Position::Direct(item.to_string(), new_pos))
                        return None

                    } else {
                        None
                    }
                },
            }
        }).unwrap()
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct Point {
    x: i32,
    y: i32
}

impl Point {
    fn add(&self, other: &Point) -> Self {
        Point { x: self.x + other.x, y: self.y + other.y  }
    }

    fn invert(&self) -> Self {
        Point { x: -self.x, y: -self.y }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Position {
    Direct(String, Point),
    RelativeToReference(String, String, Point),
    BetweenReference(String, String, String),
}

fn read_input(filename: &String) -> io::Result<Vec<Position>> {
    let file_in = File::open(filename)?;
    Ok(
        BufReader::new(file_in).lines().map(|x|parse(&x.unwrap())  ).collect()
    )
}



fn parse(line: &str) -> Position {
    static DIRECT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(\w+)\s+is at\s+([+-]?\d+)\s*,\s*([+-]?\d+)$"
        ).unwrap()
    });

    static RELATIVE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(\w+)\s+is\s+([+-]?\d+)\s*,\s*([+-]?\d+)\s+from\s+(\w+)$"
        ).unwrap()
    });

    static BETWEEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(\w+)\s+is between\s+(\w+)\s+and\s+(\w+)$"
        ).unwrap()
    });

    let line = line.trim();

    if let Some(cap) = DIRECT.captures(line) {
        return Position::Direct(
            cap[1].to_string(),
            Point {
                x: cap[2].parse().unwrap(),
                y: cap[3].parse().unwrap(),
            },
        );
    }

    if let Some(cap) = RELATIVE.captures(line) {
        return Position::RelativeToReference(
            cap[1].to_string(),
            cap[4].to_string(),
            Point {
                x: cap[2].parse().unwrap(),
                y: cap[3].parse().unwrap(),
            },
        );
    }

    if let Some(cap) = BETWEEN.captures(line) {
        return Position::BetweenReference(
            cap[1].to_string(),
            cap[2].to_string(),
            cap[3].to_string(),
        );
    }

    panic!("Invalid position: {}", line);
}

