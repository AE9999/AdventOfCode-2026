use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;

    let res: usize = input.iter().map(|target| solve_quickly(target)).sum();
    println!("{} is the total number of required instructions", res);

    let input2 = input.concat();

    let res = solve_quickly(&input2);

    println!("{} is the fewest number of instructions required to reprint the single giant barcode",
             res);

    Ok(())
}

fn solve_quickly(target: &[char]) -> usize {
    for i in 1..=target.len() {
        let mut columns: Vec<Option<char>> = vec![None; i];
        let mut valid = true;

        for (index, &c) in target.iter().enumerate() {
            if c == '?' {
                continue;
            }

            let column = index % i;

            match columns[column] {
                None => {
                    columns[column] = Some(c);
                }
                Some(existing) if existing != c => {
                    valid = false;
                    break;
                }
                _ => {}
            }
        }

        if valid {
            return i;
        }
    }
    0 // Empty target
}

fn read_input(filename: &String) -> io::Result<Vec<Vec<char>>> {
    let file_in = File::open(filename)?;
    Ok(
        BufReader::new(file_in).lines().map(|x| x.unwrap().chars().collect()).collect()
    )
}

