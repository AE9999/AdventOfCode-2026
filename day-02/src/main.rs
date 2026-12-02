use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use std::collections::{HashMap, HashSet};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let input = read_input(input)?;
    input.iter().for_each(|line| solve1(&line) );
    input.iter().for_each(|line| solve2(&line) );
    Ok(())
}


fn solve1(input: &[char]) {
    let pattern = "roygbv".chars().collect::<Vec<_>>();
    let map = calculatate_distances(&pattern);
    let mut location = pattern[0];
    let mut distance = 0;
    input.iter().for_each(|destination| {
        distance += map.get(&(location, *destination)).unwrap();
        location = *destination
    });
    println!("{} is the distance the robot travels", distance)
}

fn solve2(input: &[char]) {
    let pattern = "roygbv".chars().collect::<Vec<_>>();

    let distance_map = calculatate_distances(&pattern);
    let amounts = count_chars(input);

    let mut location = pattern[0];
    let mut seen: HashSet<char> = HashSet::new();
    let mut distance = 6; // There is an off by one somewhere

    loop {


        let inc =
            distance_map.get(&(location, location)).unwrap()
                * (amounts.get(&location).or(Some(&0)).unwrap() - 1);
        distance += inc;

        seen.insert(location);

        let next_location: Option<char> = pattern.iter()
                                                 .copied()
                                                 .filter(|c| !seen.contains(c) &&  amounts.contains_key(c))
                                                 .max_by_key(|&c| distance_map[&(location, c)]);

        match next_location {
            Some(next) => {
                distance += distance_map[&(location, next)];
                location = next;
            }
            None => break,
        }
    };

    println!("{} is the distance the rearranged program cause the robot to travel", distance)
}

fn calculatate_distances(pattern: &Vec<char>) -> HashMap<(char, char), i64> {
    let len = pattern.len();

    (0..len)
        .flat_map(|i| {
            ((i + 1)..len).flat_map(move |j| {
                [
                    ((pattern[i], pattern[j]), (j - i) as i64),
                    ((pattern[j], pattern[i]), (len - j + i) as i64),
                ]
            })
        })
        .chain(pattern.iter().map(|&c| ((c, c), len as i64)))
        .collect()
}

fn count_chars(input: &[char]) -> HashMap<char, i64> {
    input.iter().fold(HashMap::new(), |mut acc, &c| {
        *acc.entry(c).or_default() += 1;
        acc
    })
}


fn read_input(filename: &String) -> io::Result<Vec<Vec<char>>> {
    let file_in = File::open(filename)?;
    Ok(BufReader::new(file_in).lines().map(|x| x.unwrap().chars().collect()).collect())
}
