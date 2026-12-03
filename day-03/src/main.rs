use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use itertools::Itertools;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;

    solve1(&input);
    solve2(&input);
    Ok(())
}


fn solve1(grid: &Grid) {
    let count = grid.point_pairs()
        .filter(|[l, r]| check(l, r, grid))
        .count();

    println!("{}", count);
}

fn solve2(grid: &Grid) {
    let count = grid.point_pairs()
        .filter(|[l, r]| check_rotated(l, r, grid))
        .count();

    println!("{}", count);
}

fn check(l: &Point, r: &Point, grid: &Grid) -> bool {
    if l.y != r.y { return false };
    if l.x == r.x { return false };

    let mut effective_upper_left = l;
    let mut effective_upper_right = r;

    if l.x > r.x {
        effective_upper_left = r;
        effective_upper_right = l;
    }
    let d = effective_upper_right.x - effective_upper_left.x;
    let dy = Point::new(0, d);


    let ll = effective_upper_left.add(&dy);
    let lr = effective_upper_right.add(&dy);

    grid.char_at(&ll) == Some(&'#') && grid.char_at(&lr) == Some(&'#')
}


fn check_rotated(l: &Point, r: &Point, grid: &Grid) -> bool {

    let mut effective_upper_left = l;
    let mut effective_upper_right = r;

    if l.x > r.x {
        effective_upper_left = r;
        effective_upper_right = l;
    }

    let dx = effective_upper_left.x - effective_upper_right.x;
    let dy = effective_upper_left.y - effective_upper_right.y;

    if dy < 0 {
        return false;
    }


    let lr = effective_upper_left.add(&Point::new(-dy, dx));
    let ll  = lr.add(&Point::new(-dx, -dy));


    grid.char_at(&ll) == Some(&'#') && grid.char_at(&lr) == Some(&'#')
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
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

    fn points(&self) -> impl Iterator<Item = Point> + Clone + '_ {
        let w = self.width();
        let h = self.height();

        (0..w)
            .flat_map(move |x| {
                (0..h).map(move |y| Point::new(x, y))
            })
            .filter(move |p| self.char_at(p) == Some(&'#'))
    }

    fn point_pairs(&self) -> impl Iterator<Item = [Point; 2]> + '_ {
        self.points().array_combinations::<2>()
    }
}


fn read_input(filename: &String) -> io::Result<Grid> {
    let file_in = File::open(filename)?;
    Ok(Grid {
        grid: BufReader::new(file_in).lines().map(|x| x.unwrap().chars().collect()).collect()
    })
}

