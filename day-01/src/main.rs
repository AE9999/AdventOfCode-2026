use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::collections::HashMap;
use itertools::Itertools;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;
    solve(&input);

    Ok(())
}


fn solve(input: &[i64]) {
    let counts = input.iter().fold(HashMap::<i64, i64>::new(), |mut acc, &x| {
        *acc.entry(x).or_default() += 1;
        acc
    });

    let result: i64 = counts.iter()
        .sorted_unstable_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .map(|(key, _)| *key)
        .product();

    println!("{} is what you get if you multiply together the three IDs which appear most often", result);


    let result: i64 = counts.iter()
        .sorted_unstable_by(|b, a| b.1.cmp(a.1))
        .take(3)
        .map(|(key, _)| *key)
        .product();

    println!("{} is what you get if you multiply together the three IDs which appear least often", result);
}

fn read_input(filename: &String) -> io::Result<Vec<i64>> {
    let file_in = File::open(filename)?;
    Ok(BufReader::new(file_in).lines().map(|x| x.unwrap().parse::<i64>().unwrap() ).collect())
}
