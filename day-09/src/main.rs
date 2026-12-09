use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::hash::Hash;


fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let grid = read_input(input)?;

    solve(&grid);

    Ok(())
}

fn solve(grid: &Grid) {
    let mut g = grid.clone();
    let res = set_forced(&mut g);
    println!("{} microseconds it would take take to print a partially-repaired mainboard with as many traces as you can deduce", res);
}

fn set_forced(grid: &mut Grid) -> usize {

    let mut forced_print_cost = 0usize;

    loop {
        println!("Starting iteration");
        grid.print();
        let to_update : Vec<(Point, char)> =
            grid.points().filter_map(|point| {
                match grid.char_at(&point).unwrap() {
                    &'#' => {
                        None
                    },
                    &'.' => {
                        let up =  point.add(&Point { x: 0, y: -1});
                        let down = point.add(&Point { x: 0, y: 1});
                        let left = point.add(&Point { x: -1, y: 0});
                        let right = point.add(&Point { x: 1, y: 0});

                        let free_neighbours = grid.free_neighbours(&point);
                        let connectable_neighbours = grid.connectable_neighbours(&point);
                        let mut effective_endpoints: Vec<Point> = Vec::new();

                        if free_neighbours.len() == 2 && connectable_neighbours.len() == 0 {
                            effective_endpoints.push(free_neighbours[0].clone());
                            effective_endpoints.push(free_neighbours[1].clone());
                        } else if connectable_neighbours.len() == 2 {
                            effective_endpoints.push(connectable_neighbours[0].clone());
                            effective_endpoints.push(connectable_neighbours[1].clone());
                        } else if connectable_neighbours.len() == 1 && free_neighbours.len() == 1 {
                            effective_endpoints.push(free_neighbours[0].clone());
                            effective_endpoints.push(connectable_neighbours[0].clone());
                        } else {
                            return None
                        }

                        // effective_endpoints

                        if effective_endpoints.contains(&up) &&
                            effective_endpoints.contains(&down) {
                            println!("point: {:?} -> effective_endpoints: {:?} -> | ", point, effective_endpoints );
                            Some((point, '|'))
                        } else if  effective_endpoints.contains(&left) &&
                            effective_endpoints.contains(&right) {
                            println!("point: {:?} -> effective_endpoints: {:?} -> - ", point, effective_endpoints );
                            Some((point, '-'))
                        }  else if effective_endpoints.contains(&up) &&
                            effective_endpoints.contains(&left) {
                            println!("point: {:?} -> effective_endpoints: {:?} -> J ", point, effective_endpoints );
                            Some((point, 'J'))
                        } else if effective_endpoints.contains(&up) &&
                            effective_endpoints.contains(&right) {
                            println!("point: {:?} -> effective_endpoints: {:?} -> L ", point, effective_endpoints );
                            Some((point, 'L'))
                        } else if effective_endpoints.contains(&down) &&
                            effective_endpoints.contains(&left) {
                            println!("point: {:?} -> effective_endpoints: {:?} -> 7 ", point, effective_endpoints );
                            Some((point, '7'))
                        } else if effective_endpoints.contains(&down) &&
                            effective_endpoints.contains(&right) {
                            println!("point: {:?} -> effective_endpoints: {:?} -> F ", point, effective_endpoints );
                            Some((point, 'F'))
                        } else {
                            panic!("Inconsistent state B")
                        }
                    },
                    &'|' => {
                        None
                    },
                    &'-' => {
                        None
                    },
                    &'F' => {
                        None
                    },
                    &'7' => {
                        None
                    },
                    &'L' => {
                        None
                    },
                    &'J' => {
                        None
                    },
                    &_ => {
                        panic!("Unexpected input")
                    }
                }
            }).collect();

        let update_cost: usize = to_update.iter().map(|(point, c)| {
            grid.update_char(&point, *c);
            let base_cost: usize = match &c {
                &'|' => {
                    2
                },
                &'-' => {
                    3
                },
                &'F' => {
                    5
                },
                &'7' => {
                    7
                },
                &'L' => {
                    11
                },
                &'J' => {
                    13
                },
                &_ => {
                    panic!("Unexpected input")
                }
            };
            let position_factor : usize = 1usize + (point.y as usize) + ((point.x as usize)  * 1000);
            println!("char: {}, point {:?}, =>  Base cost: {} Position factor: {}",
                     c, point,  base_cost, position_factor);

            return  base_cost * position_factor;

        }).sum();

        if update_cost == 0 {
            break
        } else {
            forced_print_cost += update_cost
        }
    }

    forced_print_cost
}

#[derive(Hash, Eq, PartialEq, Copy, Debug, Clone)]
struct Point {
    x: i32,
    y: i32
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    fn add(&self, other: &Point) -> Self {
        Point { x: self.x + other.x, y: self.y + other.y  }
    }
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct  Grid {
    grid: Vec<Vec<char>>
}

impl Grid {
    fn height(&self) -> i32 {
        self.grid.len() as i32
    }

    fn width(&self) -> i32  {
        self.grid.get(0).unwrap().len() as i32
    }

    fn update_char(&mut self, point: &Point, new_value: char) {
        self.grid.get_mut(point.y as usize).unwrap()[point.x as usize] = new_value;
    }

    fn char_at (&self, point: &Point) -> Option<&char> {
        if point.x < 0
            || point.x >= self.width()
            || point.y < 0
            || point.y >= self.height() {
            None
        } else {
            self.grid
                .get(point.y as usize)
                .and_then(|row| row.get(point.x as usize))
        }
    }

    fn free_neighbours(&self, point: &Point) -> Vec<Point> {
        let dxdys =
            vec![
                Point::new(-1, 0),
                Point::new(1, 0),
                Point::new(0, 1),
                Point::new(0, -1),
            ];
        dxdys.iter().filter_map(|&dxdy| {
            let n_point = point.add(&dxdy);
            let nchar = self.char_at(&n_point);
            match nchar {
                Some('.') => {
                    Some(n_point)
                }
                _ => {
                    None
                }
            }
        }).collect()
    }

    fn connectable_neighbours(&self, point: &Point) -> Vec<Point>  {
        let dxdys =
            vec![
                (Point::new(-1, 0), ['-', 'F', 'L' ]),
                (Point::new(1, 0), ['-', 'J', '7' ]),
                (Point::new(0, 1), ['|', 'L', 'J']),
                (Point::new(0, -1),  ['|', 'F', '7']),
            ];

        dxdys.iter().filter_map(|&(dxdy, connectable_chars)| {
            let n_point = point.add(&dxdy);
            let nchar = self.char_at(&n_point);
            if nchar.is_none() {
                None
            } else {
                let n_char = nchar.unwrap();
                if connectable_chars.contains(n_char) {
                   Some(n_point)
                } else {
                    None
                }
            }
        }).collect()
    }

    fn points(&self) -> impl Iterator<Item = Point> + Clone + '_ {
        let w = self.width();
        let h = self.height();

        (0..w)
            .flat_map(move |x| {
                (0..h).map(move |y| Point::new(x, y))
            })

    }

    fn print(&self) {
        for row in self.grid.iter() {
            println!("{:?}", row);
        }
    }
}


fn read_input(filename: &String) -> io::Result<Grid> {
    let file_in = File::open(filename)?;
    Ok(Grid {
        grid: BufReader::new(file_in).lines().map(|x| x.unwrap().chars().collect()).collect()
    })
}

