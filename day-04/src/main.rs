use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;

    let res: usize = input.iter().map(|target| solve(target, Vec::new())).sum();
    println!("{} is the total number of required instructions", res);

    let input2 = input.concat();

    let res = solve(&input2, Vec::new());

    println!("{} is the fewest number of instructions required to reprint the single giant barcode",
             res);

    Ok(())
}

fn solve(target: &Vec<char>,
         mut current_pattern: Vec<char>) -> usize {

    let candidates =  &['r', 'o', 'y', 'g', 'b', 'v'];

    let i = current_pattern.len();

    for i in i..target.len() {
        if current_pattern_prints_target(target, &current_pattern) {
            return current_pattern.len();
        }

        if target[i] == '?' {
            return candidates.iter()
                .map(|&c| {
                    let mut next_pattern = current_pattern.clone();
                    next_pattern.push(c);
                    solve(target, next_pattern)
                })
                .min()
                .unwrap();
        } else {
            current_pattern.push(target[i]);
        }
    }
    current_pattern.len()
}

fn current_pattern_prints_target(
    target: &[char],
    current_pattern: &[char],
) -> bool {
    if target.is_empty() {
        return true;
    }

    if current_pattern.is_empty() {
        return false;
    }

    let repetitions = target.len().div_ceil(current_pattern.len());
    let repeated = current_pattern.repeat(repetitions);

    repeated.windows(target.len()).any(|window| {
        window.iter()
            .zip(target.iter())
            .all(|(p, t)| *t == '?' || p == t)
    })
}


fn read_input(filename: &String) -> io::Result<Vec<Vec<char>>> {
    let file_in = File::open(filename)?;
    Ok(
        BufReader::new(file_in).lines().map(|x| x.unwrap().chars().collect()).collect()
    )
}

