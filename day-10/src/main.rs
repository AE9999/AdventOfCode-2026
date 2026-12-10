use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::collections::{HashSet, HashMap};
use std::collections::VecDeque;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let grids = read_input(input)?;
    solve1(&grids);
    solve2(&grids);
    Ok(())
}

fn solve1(grids: &Vec<Grid>) {
    let res: usize = grids.iter().map(solve1_grid).product();
    println!("{} do you get if you multiply these values together", res);
}

fn solve1_grid(grid: &Grid) -> usize {
    let res = grid.robots().map(|robot| solve1_grid_robot(grid, robot)).sum();
    println!("Res => {}", res);
    res
}

fn solve1_grid_robot(grid: &Grid, point: Point) -> usize {
    let mut cache :  HashSet<Point> = HashSet::new();

    let mut queue: VecDeque<(Point, usize)> = VecDeque::new();

    queue.push_back((point, 0));

    while let Some((point, step)) = queue.pop_front() {
        if cache.contains(&point) {
            continue
        }

        cache.insert(point);

        if grid.char_at(&point) == Some(&'S') {
            println!("\tFound: {}", step);
            return step;
        }

        point.neighbours()
             .filter(|point| grid.char_at(point) == Some(&'.') || grid.char_at(point) == Some(&'S')
                                     && !cache.contains(&point)).for_each(|point| {
            queue.push_back((point, step + 1));
        })
    }
    panic!("Unreachable state")
}

fn heuristic(state: &[Point], targets: &[Point]) -> usize {
    state.iter()
        .map(|robot| {
            targets.iter()
                .map(|target| {
                    robot.x.abs_diff(target.x) as usize
                        + robot.y.abs_diff(target.y) as usize
                })
                .min()
                .unwrap()
        })
        .max()
        .unwrap_or(0)
}

fn solve2(grids: &Vec<Grid>) {
    let res: usize = grids.iter().map(solve2_grid).product();
    println!("{} do you get if you multiply these values together", res);
}

fn solve2_grid(grid: &Grid) -> usize {
    let mut starts: Vec<Point> = grid.robots().collect();
    let mut targets: Vec<Point> = grid.targets().collect();

    starts.sort_unstable();
    targets.sort_unstable();

    assert_eq!(starts.len(), targets.len());

    let dxdys = [
        Point::new(-1, 0),
        Point::new(1, 0),
        Point::new(0, -1),
        Point::new(0, 1),
    ];

    let mut ub = usize::MAX;
    let mut lbs: HashMap<Vec<Point>, usize> = HashMap::new();

    let mut queue: BinaryHeap<Reverse<(usize, usize, Vec<Point>)>> =
        BinaryHeap::new();

    queue.push(Reverse((
        heuristic(&starts, &targets),
        0,
        starts.clone(),
    )));

    lbs.insert(starts, 0);

    while let Some(Reverse((estimate, step, state))) = queue.pop() {
        // Skip if we have previously reached this state in fewer steps.
        if lbs.get(&state).is_some_and(|&lb| lb < step) {
            continue;
        }

        if estimate >= ub {
            break;
        }

        if state == targets {
            ub = step;
            continue;
        }

        let next_step = step + 1;

        if next_step >= ub {
            continue;
        }

        // Generate one successor state for each global direction.
        for dxdy in &dxdys {
            let next_state = move_robots(grid, &state, dxdy);

            // Ignore commands that do not change the state.
            if next_state == state {
                continue;
            }

            // Skip if an equally good or better path already exists.
            if lbs.get(&next_state)
                .is_some_and(|&lb| lb <= next_step)
            {
                continue;
            }

            let estimate =
                next_step + heuristic(&next_state, &targets);

            if estimate >= ub {
                continue;
            }

            lbs.insert(next_state.clone(), next_step);

            queue.push(Reverse((
                estimate,
                next_step,
                next_state,
            )));
        }
    }

    assert_ne!(ub, usize::MAX, "No solution found");

    println!("Res => {}", ub);
    ub
}

fn move_robots(
    grid: &Grid,
    state: &[Point],
    dxdy: &Point,
) -> Vec<Point> {
    let mut next_state: Vec<Point> = state.iter()
        .map(|robot| {
            let candidate = robot.add(dxdy);

            match grid.char_at(&candidate).copied() {
                Some('.' | 'S' | '@') => candidate,
                _ => *robot,
            }
        })
        .collect();

    next_state.sort_unstable();

    next_state
}



#[derive(Hash, Eq, PartialEq, Copy, Debug, Clone, PartialOrd, Ord)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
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

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct Grid {
    grid: Vec<Vec<char>>,
}

impl Grid {
    fn height(&self) -> i32 {
        self.grid.len() as i32
    }

    fn width(&self) -> i32 {
        self.grid[0].len() as i32
    }

    fn char_at(&self, point: &Point) -> Option<&char> {
        if point.x < 0 || point.y < 0 {
            return None;
        }

        self.grid
            .get(point.y as usize)
            .and_then(|row| row.get(point.x as usize))
    }

    fn points(&self) -> impl Iterator<Item = Point> + Clone + '_ {
        let w = self.width();
        let h = self.height();

        (0..w).flat_map(move |x| {
            (0..h).map(move |y| Point::new(x, y))
        })
    }

    fn robots(&self) -> impl Iterator<Item = Point> + Clone + '_ {
        self.points().filter(|point: &Point| self.char_at(&point) == Some(&'@'))
    }

    fn targets(&self) -> impl Iterator<Item = Point> + Clone + '_ {
        self.points().filter(|point: &Point| self.char_at(&point) == Some(&'S'))
    }
}

fn read_input(filename: &str) -> io::Result<Vec<Grid>> {
    let mut current_grid: Vec<Vec<char>> = Vec::new();

    let mut rvalue = Vec::new();

    let file = File::open(filename)?;

    for line in BufReader::new(file).lines() {
        let line = line.unwrap();
        if line.is_empty() {
            rvalue.push( Grid { grid: current_grid.clone() });
            current_grid.clear();
        } else {
            current_grid.push(line.chars().collect());
        }
    }

    rvalue.push( Grid { grid: current_grid.clone() });

    Ok(rvalue)
}