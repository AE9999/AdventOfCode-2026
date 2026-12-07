use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::hash::Hash;


fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let mut random_puzzle = read_input(input)?;

    solve1(&random_puzzle);

    random_puzzle.start += 100000000000000;

    solve2(&random_puzzle);

    Ok(())
}

fn solve1(random_puzzle: &RandomPuzzle) {

    let mut current_seed = random_puzzle.seed.clone();
    let mut window: usize = 1;
    let mut pointer: usize = 0;

    let start = (random_puzzle.start -1) as usize;
    let length = random_puzzle.length as usize;
    let end = start + length;

    while current_seed.len() < end {
        // Reverse the current window and append it to the seed.
        let reversed: Vec<char> = current_seed[pointer..pointer + window]
            .iter()
            .rev()
            .copied()
            .collect();

        // let old = current_seed.clone();

        current_seed.extend(reversed);

        pointer += 1;
        window += 1;

        // println!("{:?} => {:?}", old, current_seed);
    }

    let result: String = current_seed[start..end]
        .iter()
        .collect();

    println!("{} is the password", result);

}


fn solve2(random_puzzle: &RandomPuzzle) {
    let start = (random_puzzle.start - 1) as u128;
    let length = random_puzzle.length as u128;
    let end = start + length;

    let res: String = (start..end)
        .map(|index| reverse_char_at(index, random_puzzle))
        .collect();

    println!("{} is the new password", res);
}

fn reverse_char_at(
    mut index: u128,
    random_puzzle: &RandomPuzzle,
) -> char {
    let seed_length = random_puzzle.seed.len() as u128;

    assert!(seed_length >= 2, "Seed must contain at least two characters");

    while index >= seed_length {
        let offset = index - seed_length;

        // Determine which iteration generated this character.
        let iteration = ((8 * offset + 1).isqrt() + 1) / 2;

        // Starting index of the generated block.
        let block_start =
            seed_length + iteration * (iteration - 1) / 2;

        // Position within the reversed block.
        let local_index = index - block_start;

        // Map back to the original source index.
        index = 2 * (iteration - 1) - local_index;
    }

    random_puzzle.seed[index as usize]
}


#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct RandomPuzzle {
    seed: Vec<char>,
    start: u64,
    length: u64

}

fn read_input(filename: &String) -> io::Result<RandomPuzzle> {
    let file_in = File::open(filename)?;
    let mut reader = BufReader::new(file_in).lines();


    let seed_line =reader.next().unwrap().unwrap();
    let mut seed_reader = seed_line.split(": ");
    seed_reader.next();
    let seed: Vec<char> = seed_reader.next().unwrap().chars().collect();


    let s_line = reader.next().unwrap().unwrap();
    let mut s_reader = s_line.split(": ");
    s_reader.next();
    let start = s_reader.next().unwrap().parse::<u64>().unwrap();

    let r_line = reader.next().unwrap().unwrap();
    let mut l_reader = r_line.split(": ");
    l_reader.next();
    let length = l_reader.next().unwrap().parse::<u64>().unwrap();

    Ok( RandomPuzzle {
        seed,
        start,
        length
    } )
}

