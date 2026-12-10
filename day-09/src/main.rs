use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use good_lp::{
    constraint, variable, variables, Expression, ResolutionError,
    Solution, SolverModel,
};
use good_lp::solvers::highs::highs;
use indicatif::ProgressBar;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

const UP: u8 = 0b0001;
const DOWN: u8 = 0b0010;
const LEFT: u8 = 0b0100;
const RIGHT: u8 = 0b1000;

const TRACES: [(char, u8); 6] = [
    ('|', UP | DOWN),
    ('-', LEFT | RIGHT),
    ('F', DOWN | RIGHT),
    ('7', DOWN | LEFT),
    ('L', UP | RIGHT),
    ('J', UP | LEFT),
];

// Each entry contains an offset, direction, and opposite direction.
const DIRECTIONS: [(Point, u8, u8); 4] = [
    (Point { x: 0, y: -1 }, UP, DOWN),
    (Point { x: 0, y: 1 }, DOWN, UP),
    (Point { x: -1, y: 0 }, LEFT, RIGHT),
    (Point { x: 1, y: 0 }, RIGHT, LEFT),
];

fn trace_mask(c: char) -> u8 {
    match c {
        '|' => UP | DOWN,
        '-' => LEFT | RIGHT,
        'F' => DOWN | RIGHT,
        '7' => DOWN | LEFT,
        'L' => UP | RIGHT,
        'J' => UP | LEFT,
        '.' | '#' => 0,
        _ => panic!("Unexpected character: {}", c),
    }
}

fn main() -> io::Result<()> {
    let filename = env::args().nth(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Usage: program <input-file>")
    })?;

    let grid = read_input(&filename)?;

    solve(&grid)?;

    let result = solve2(&grid, None).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "No valid circuit found")
    })?;

    println!("{} microseconds would it take to print", result.cost());

    Ok(())
}

// Part one: deduce forced traces without guessing.
fn solve(grid: &Grid) -> io::Result<()> {
    let mut grid = grid.clone();

    if !set_forced(&mut grid) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "The original grid is inconsistent",
        ));
    }

    println!(
        "{} microseconds it would take to print a partially-repaired mainboard with as many traces as you can deduce",
        grid.cost()
    );

    Ok(())
}

// Part two: solve a binary CSP using HiGHS and subtour elimination.
#[derive(Debug, Clone, Copy)]
struct Edge {
    u: usize,
    v: usize,
    u_direction: u8,
    v_direction: u8,
}

fn solve2(grid: &Grid, _changed: Option<Point>) -> Option<Grid> {
    let mut grid = grid.clone();

    // Cheap, sound local deductions before constructing the MILP.
    if !set_forced(&mut grid) {
        return None;
    }

    let points: Vec<Point> = grid.points()
        .filter(|p| grid.char_at(p) != Some(&'#'))
        .collect();

    if points.len() < 4 || points.len() % 2 != 0 {
        // A cycle on a square grid has even length, at least four.
        return None;
    }

    let point_ids: HashMap<Point, usize> = points.iter()
        .copied()
        .enumerate()
        .map(|(i, point)| (point, i))
        .collect();

    // Only keep edges consistent with the fixed traces.
    // Generate right/down edges so each undirected edge occurs once.
    let mut edges = Vec::<Edge>::new();
    let mut incident = vec![Vec::<usize>::new(); points.len()];

    for (u, point) in points.iter().enumerate() {
        let c = *grid.char_at(point).unwrap();

        for (offset, direction, opposite) in DIRECTIONS {
            if direction != RIGHT && direction != DOWN {
                continue;
            }

            let neighbour = point.add(&offset);
            let Some(&v) = point_ids.get(&neighbour) else {
                continue;
            };

            let nc = *grid.char_at(&neighbour).unwrap();

            if c != '.' && trace_mask(c) & direction == 0 {
                continue;
            }
            if nc != '.' && trace_mask(nc) & opposite == 0 {
                continue;
            }

            let edge_id = edges.len();
            edges.push(Edge {
                u, v,
                u_direction: direction,
                v_direction: opposite,
            });
            incident[u].push(edge_id);
            incident[v].push(edge_id);
        }
    }

    if incident.iter().any(|ids| ids.len() < 2) {
        return None;
    }

    // Each cut is a list of edges crossing a previously disconnected
    // component. Require at least two of these edges to be selected.
    let mut cuts: Vec<Vec<usize>> = Vec::new();

    let progress = ProgressBar::new_spinner();
    progress.enable_steady_tick(Duration::from_millis(100));

    let mut round = 0usize;

    loop {
        round += 1;
        progress.set_message(format!(
            "MILP round {round}: {} vertices, {} edges, {} cuts",
            points.len(), edges.len(), cuts.len()
        ));

        let mut vars = variables!();
        let x: Vec<_> = edges.iter()
            .map(|_| vars.add(variable().binary()))
            .collect();

        // Feasibility only: we want any valid circuit, not cheapest cost.
        let mut model = vars.minimise(0.0).using(highs);

        // Every non-wall cell must have exactly two selected edges.
        // For a fixed trace, only its two permitted edges were created;
        // hence both are necessarily selected.
        for ids in &incident {
            let degree: Expression = ids.iter()
                .map(|&id| x[id])
                .sum();
            model.add_constraint(constraint!(degree == 2));
        }

        // All subtour-elimination constraints found so far.
        for ids in &cuts {
            let crossing: Expression = ids.iter()
                .map(|&id| x[id])
                .sum();
            model.add_constraint(constraint!(crossing >= 2));
        }

        let solution = match model.solve() {
            Ok(solution) => solution,
            Err(ResolutionError::Infeasible) => {
                progress.finish_with_message("No valid circuit exists");
                return None;
            }
            Err(err) => {
                progress.finish_and_clear();
                panic!("HiGHS failed: {err}");
            }
        };

        // Decode the selected edges and find connected components.
        let mut adjacency = vec![Vec::<usize>::new(); points.len()];
        let mut masks = vec![0u8; points.len()];

        for (id, edge) in edges.iter().enumerate() {
            if solution.value(x[id]) > 0.5 {
                adjacency[edge.u].push(edge.v);
                adjacency[edge.v].push(edge.u);
                masks[edge.u] |= edge.u_direction;
                masks[edge.v] |= edge.v_direction;
            }
        }

        assert!(adjacency.iter().all(|ns| ns.len() == 2));

        let (component, count) = connected_components(&adjacency);

        if count == 1 {
            for (i, point) in points.iter().enumerate() {
                let trace = TRACES.iter()
                    .find(|&&(_, mask)| mask == masks[i])
                    .expect("Invalid degree-two trace")
                    .0;
                grid.update_char(point, trace);
            }

            assert!(grid.valid_circuits());
            progress.finish_with_message(format!(
                "Found one complete circuit in {round} MILP round(s)"
            ));
            return Some(grid);
        }

        // Identify the crossing edges of all components in one pass.
        let mut crossing = vec![Vec::<usize>::new(); count];

        for (id, edge) in edges.iter().enumerate() {
            let cu = component[edge.u];
            let cv = component[edge.v];

            if cu != cv {
                crossing[cu].push(id);
                crossing[cv].push(id);
            }
        }

        // A component with fewer than two possible crossing edges
        // can never be part of a single Hamiltonian cycle.
        if crossing.iter().any(|ids| ids.len() < 2) {
            progress.finish_with_message("No valid circuit exists");
            return None;
        }

        // For two components these cuts are identical (complements).
        // Otherwise add every component cut.
        let cuts_to_add = if count == 2 { 1 } else { count };

        cuts.extend(crossing.into_iter().take(cuts_to_add));
    }
}

// Label components using a linear-time DFS.
fn connected_components(adjacency: &[Vec<usize>]) -> (Vec<usize>, usize) {
    let mut component = vec![usize::MAX; adjacency.len()];
    let mut count = 0;
    let mut stack = Vec::new();

    for start in 0..adjacency.len() {
        if component[start] != usize::MAX {
            continue;
        }

        component[start] = count;
        stack.push(start);

        while let Some(u) = stack.pop() {
            for &v in &adjacency[u] {
                if component[v] == usize::MAX {
                    component[v] = count;
                    stack.push(v);
                }
            }
        }

        count += 1;
    }

    (component, count)
}

// Reconsider only neighbours of cells whose values have changed.
fn set_forced(grid: &mut Grid) -> bool {
    let mut todo: VecDeque<Point> = grid.points().collect();

    while let Some(point) = todo.pop_front() {
        let c = *grid.char_at(&point).unwrap();

        if c == '.' {
            let bits = grid.candidate_bits(&point);

            match bits.count_ones() {
                0 => return false,
                1 => {
                    let trace = TRACES[bits.trailing_zeros() as usize].0;
                    grid.update_char(&point, trace);

                    for (offset, _, _) in DIRECTIONS {
                        let neighbour = point.add(&offset);

                        if grid.char_at(&neighbour).is_some() {
                            todo.push_back(neighbour);
                        }
                    }
                }
                _ => {}
            }
        } else {
            let (required, allowed) = grid.neighbour_constraints(&point);
            let mask = trace_mask(c);

            if mask & required != required || mask & allowed != mask {
                return false;
            }
        }
    }

    true
}

#[derive(Hash, Eq, PartialEq, Copy, Debug, Clone)]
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

    fn update_char(&mut self, point: &Point, c: char) {
        self.grid[point.y as usize][point.x as usize] = c;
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

    fn cost(&self) -> usize {
        self.points()
            .map(|point| {
                let base_cost = match *self.char_at(&point).unwrap() {
                    '.' | '#' => 0,
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    c => panic!("Unexpected character: {}", c),
                };

                let position_factor =
                    1 + point.y as usize + point.x as usize * 1000;

                base_cost * position_factor
            })
            .sum()
    }

    // Required: existing neighbouring traces pointing at this cell.
    // Allowed: required directions plus directions to unfilled cells.
    fn neighbour_constraints(&self, point: &Point) -> (u8, u8) {
        let mut required = 0;
        let mut allowed = 0;

        for (offset, direction, opposite) in DIRECTIONS {
            let neighbour = point.add(&offset);

            match self.char_at(&neighbour).copied() {
                Some('.') => {
                    allowed |= direction;
                }
                Some(c) if trace_mask(c) & opposite != 0 => {
                    required |= direction;
                    allowed |= direction;
                }
                _ => {}
            }
        }

        (required, allowed)
    }

    // One bit per possible trace, not per direction.
    fn candidate_bits(&self, point: &Point) -> u8 {
        let (required, allowed) = self.neighbour_constraints(point);
        let mut candidates = 0u8;

        for (i, &(_, mask)) in TRACES.iter().enumerate() {
            if mask & required == required && mask & allowed == mask {
                candidates |= 1 << i;
            }
        }

        candidates
    }

    // Assumes set_forced() has validated reciprocal local connections.
    // Reject any closed component that omits a non-wall cell.
    fn valid_circuits(&self) -> bool {
        let total = self.points()
            .filter(|point| self.char_at(point) != Some(&'#'))
            .count();

        if total == 0 {
            return false;
        }

        let mut seen: HashSet<Point> = HashSet::new();
        let mut todo = Vec::new();

        for start in self.points() {
            let c = *self.char_at(&start).unwrap();

            if c == '.' || c == '#' || !seen.insert(start) {
                continue;
            }

            todo.push(start);
            let mut size = 0usize;
            let mut closed = true;

            while let Some(point) = todo.pop() {
                size += 1;
                let mask = trace_mask(*self.char_at(&point).unwrap());

                for (offset, direction, _) in DIRECTIONS {
                    if mask & direction == 0 {
                        continue;
                    }

                    let next = point.add(&offset);

                    match self.char_at(&next).copied() {
                        Some('.') => {
                            closed = false;
                        }
                        Some(c) if trace_mask(c) != 0 => {
                            if seen.insert(next) {
                                todo.push(next);
                            }
                        }
                        _ => return false,
                    }
                }
            }

            if closed && size != total {
                return false;
            }
        }

        true
    }
}

fn read_input(filename: &str) -> io::Result<Grid> {
    let grid: Vec<Vec<char>> = BufReader::new(File::open(filename)?)
        .lines()
        .map(|line| line.map(|line| line.chars().collect()))
        .collect::<io::Result<_>>()?;

    let valid = !grid.is_empty()
        && !grid[0].is_empty()
        && grid.iter().all(|row| {
        row.len() == grid[0].len()
            && row.iter().all(|c| matches!(*c, '.' | '#' | '|' | '-' | 'F' | '7' | 'L' | 'J'))
    });

    if !valid {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Grid must be nonempty, rectangular and contain only valid trace characters",
        ));
    }

    Ok(Grid { grid })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Grid {
        Grid {
            grid: rows.iter().map(|row| row.chars().collect()).collect(),
        }
    }

    #[test]
    fn forced_square() {
        let mut g = grid(&["..", ".."]);
        assert!(set_forced(&mut g));
        assert_eq!(g, grid(&["F7", "LJ"]));
        assert_eq!(g.cost(), 20060);
        assert!(g.valid_circuits());
    }

    #[test]
    fn completed_square() {
        let g = grid(&["F7", "LJ"]);
        assert_eq!(solve2(&g, None), Some(g));
    }

    #[test]
    fn impossible_line() {
        assert!(solve2(&grid(&["..."]), None).is_none());
    }

    #[test]
    fn reject_two_closed_circuits() {
        let g = grid(&["F7#F7", "LJ#LJ"]);
        assert!(solve2(&g, None).is_none());
    }

    #[test]
    fn incoming_connection_is_required() {
        let g = grid(&["...", "F..", "..."]);
        let bits = g.candidate_bits(&Point::new(1, 1));
        assert_eq!(bits, (1 << 1) | (1 << 3) | (1 << 5));
    }

    #[test]
    fn solve_rectangle() {
        let solution = solve2(&grid(&["...", "..."]), None).unwrap();
        assert_eq!(solution, grid(&["F-7", "L-J"]));
    }

    #[test]
    fn solve_larger_rectangle() {
        let g = grid(&["....", "....", "....", "...."]);
        let solved = solve2(&g, None).unwrap();

        assert!(solved.points().all(|p| solved.char_at(&p) != Some(&'.')));
        assert!(solved.valid_circuits());
        assert!(set_forced(&mut solved.clone()));
    }

    #[test]
    fn reject_odd_number_of_cells() {
        assert!(solve2(&grid(&["...", "...", "..."]), None).is_none());
    }

}
