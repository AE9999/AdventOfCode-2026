use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::hash::Hash;
use std::collections::VecDeque;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let grid = read_input(input)?;

    solve(&grid);

    let res = solve2(&grid, None).unwrap();

    println!("{} microseconds would it take to print", res.cost());

    Ok(())
}

fn solve(grid: &Grid) {
    let mut g = grid.clone();
    set_forced(&mut g);
    let res = g.cost();
    println!("{} microseconds it would take take to print a partially-repaired mainboard with as many traces as you can deduce", res);
}

fn solve2(grid: &Grid, changed: Option<Point> ) -> Option<Grid> {
    let mut grid = grid.clone();
    set_forced(&mut grid);

    let x: Vec<Point> = grid.points()
        .filter(|point| grid.char_at(point) == Some(&'.')).collect();
    println!("remaining -> {}" , x.len());

    let rvalue =  grid.is_correct(changed);

    if !rvalue.0 {
        return None;
    }

    if rvalue.1.is_none()  {
        return Some(grid);
    }

    let point = rvalue.1.unwrap();

    for option in grid.candidates_for_point(&point) {
        let mut next_grid = grid.clone();
        next_grid.update_char(&point, option);
        let sollution = solve2(&mut next_grid, Some(point));
        if sollution.is_some() {
            return sollution
        }
    }
    return None





}

fn set_forced(grid: &mut Grid)  -> bool {

    loop {
        // println!("Starting iteration");
        // grid.print();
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
                            Some((point, '|'))
                        } else if  effective_endpoints.contains(&left) &&
                            effective_endpoints.contains(&right) {
                            Some((point, '-'))
                        }  else if effective_endpoints.contains(&up) &&
                            effective_endpoints.contains(&left) {
                            Some((point, 'J'))
                        } else if effective_endpoints.contains(&up) &&
                            effective_endpoints.contains(&right) {
                            Some((point, 'L'))
                        } else if effective_endpoints.contains(&down) &&
                            effective_endpoints.contains(&left) {
                            Some((point, '7'))
                        } else if effective_endpoints.contains(&down) &&
                            effective_endpoints.contains(&right) {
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

        if to_update.is_empty() {
            break
        }

        for (point, c) in to_update {
            grid.update_char(&point, c);
        }
    }

    true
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

    fn cost(&self) -> usize {
        self.points().map(|point| {
            let c = self.char_at(&point).unwrap();
            let base_cost: usize = match &c {
                &'.' => {
                    0
                }
                &'#' => {
                    0
                }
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
            return  base_cost * position_factor;
        }).sum()
    }

    fn best_free_point(&self) -> Option<(Point, Vec<char>)> {
        self.points()
            .filter(|point| self.char_at(point) == Some(&'.'))
            .map(|point| {
                let candidates = self.candidates_for_point(&point);
                (point, candidates)
            })
            .min_by_key(|(_, candidates)| candidates.len())
            .map(|(point, candidates)| {
                (point, candidates.into_iter().collect())
            })
    }

    fn placement_is_correct(&self, point: &Point) -> bool {
        let up =  self.char_at(&point.add(&Point { x: 0, y: -1}));
        let down = self.char_at(&point.add(&Point { x: 0, y: 1}));
        let left = self.char_at(&point.add(&Point { x: -1, y: 0}));
        let right = self.char_at(&point.add(&Point { x: 1, y: 0}));

        let can_go_up =
            up.is_some() &&  vec!['.', '|', '7', 'F'].contains(up.unwrap());
        let can_go_down =
            down.is_some() &&  vec!['.', '|', 'L', 'J'].contains(down.unwrap());
        let can_go_left =
            left.is_some() &&  vec!['.', '-', 'F', 'L'].contains(left.unwrap());
        let can_go_right =
            right.is_some() &&  vec!['.', '-', '7', 'J'].contains(right.unwrap());

        let c = self.char_at(&point).unwrap();
        match c {
            &'.' => {
                true
            },
            &'#' => {
                true
            },
            &'|' => {
                can_go_up && can_go_down
            },
            &'-' => {
                can_go_left && can_go_right
            },
            &'F' => {
                can_go_down && can_go_right
            },
            &'7' => {
                can_go_down && can_go_left
            },
            &'L' => {
                can_go_up && can_go_right
            },
            &'J' => {
                can_go_up && can_go_left
            },
            _ => {
                panic!("Unexpected state C {}", c)
            }
        }
    }

    fn candidates_for_point(&self, point: &Point) -> HashSet<char> {
        let mut candidates: HashSet<char> = vec!['|', '-', 'F' , '7', 'L', 'J' ].into_iter().collect();

        let up =  self.char_at(&point.add(&Point { x: 0, y: -1}));
        let down = self.char_at(&point.add(&Point { x: 0, y: 1}));
        let left = self.char_at(&point.add(&Point { x: -1, y: 0}));
        let right = self.char_at(&point.add(&Point { x: 1, y: 0}));

        let can_go_up =
            up.is_some() &&  vec!['.', '|', '7', 'F'].contains(up.unwrap());
        if !can_go_up {
            candidates.retain(|c| ! vec!['|', 'L', 'J'].contains(c));
        }

        let can_go_down =
            down.is_some() &&  vec!['.', '|', 'L', 'J'].contains(down.unwrap());
        if !can_go_down {
            candidates.retain(|c| ! vec!['|', 'F', '7'].contains(c));
        }


        let can_go_left =
            left.is_some() &&  vec!['.', '-', 'F', 'L'].contains(left.unwrap());
        if !can_go_left {
            candidates.retain(|c| ! vec!['-', '7', 'J'].contains(c));
        }

        let can_go_right =
            right.is_some() &&  vec!['.', '-', '7', 'J'].contains(right.unwrap());

        if !can_go_right {
            candidates.retain(|c| ! vec!['-', 'F', 'L'].contains(c));
        }
        candidates
    }




    fn is_correct(&self, start: Option<Point>) -> (bool, Option<Point>) {
        let mut seen: HashSet<Point> = HashSet::new();
        let mut todo: VecDeque<Point> = VecDeque::new();
        let mut closed = true;
        let mut next_branch: Option<Point> = None;

        if self.points().any(
            |point| {!self.placement_is_correct(&point)}
        ) {
            return (false, None);
        }

        let start =
            if start.is_some() { start.unwrap() }
            else { self.best_free_point().unwrap().0 };

        let amount_of_circuits =
            self.points()
                .filter(|point| {
                    let char = self.char_at(point);
                    char != Some(&'.') && char != Some(&'#')
                }).count();

        todo.push_back(start);

        while let Some(point) = todo.pop_front() {
            let c = self.char_at(&point).unwrap();

            seen.insert(point);

            let still_closed = match c {
                &'.' => {
                    false
                },
                &'|' => {
                    true
                },
                &'-' => {
                    true
                },
                &'F' => {
                    true
                },
                &'7' => {
                    true
                },
                &'L' => {
                    true
                },
                &'J' => {
                    true
                },
                _ => {
                    panic!("Unexpected state C, {:?} -> {} ", point, c);
                }
            };

            let next_entries = match c {
                &'.' => {
                    next_branch = Some(point);
                    Vec::new()
                }
                &'#' => {
                    panic!("Unexpected state E");
                }
                &'|' => {
                    vec![
                        point.add(&Point::new(0, -1)),
                        point.add(&Point::new(0, 1)),
                    ]
                },
                &'-' => {
                    vec![
                        point.add(&Point::new(-1, 0)),
                        point.add(&Point::new(1, 0)),
                    ]
                },
                &'F' => {
                    vec![
                        point.add(&Point::new(1, 0)),
                        point.add(&Point::new(0, 1)),
                    ]
                },
                &'7' => {
                    vec![
                        point.add(&Point::new(-1, 0)),
                        point.add(&Point::new(0, 1)),
                    ]
                },
                &'L' => {
                    vec![
                        point.add(&Point::new(1, 0)),
                        point.add(&Point::new(0, -1)),
                    ]
                },
                &'J' => {
                    vec![
                        point.add(&Point::new(-1, 0)),
                        point.add(&Point::new(0, -1)),
                    ]
                },
                _ => {
                    panic!("Unexpected state D")
                }
            };

            if !still_closed {
                closed = false;
            }

            for next_entry in next_entries {
                if !seen.contains(&next_entry) {
                    todo.push_back(next_entry);
                }
            }
        }

        let correct = !closed || seen.len() == amount_of_circuits;

        if !correct {
            return (false, None)
        }

        let next =
            if next_branch.is_some() {
                println!("Set branch {:?}", next_branch.unwrap());
                next_branch
            }
            else {
                self.best_free_point().map(|x| x.0)
            };

        (correct, next)
    }
}


fn read_input(filename: &String) -> io::Result<Grid> {
    let file_in = File::open(filename)?;
    Ok(Grid {
        grid: BufReader::new(file_in).lines().map(|x| x.unwrap().chars().collect()).collect()
    })
}

