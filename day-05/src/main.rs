extern crate core;

use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::env;
use regex::Regex;
use itertools::iproduct;
use std::collections::VecDeque;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    let microwave = read_input(input)?;

    solve1(&microwave);

    solve2(&microwave);

    Ok(())
}

fn solve1(microwave: &Microwave)  {
    let n = microwave.buttons.len();

    let set: HashSet<u64> = iproduct!(0..n, 0..n, 0..n)
        .map(|(i, j, k)| {
            let mut tmp = microwave.clone();

            tmp.press_button(&microwave.buttons[i]);
            tmp.press_button(&microwave.buttons[j]);
            tmp.press_button(&microwave.buttons[k]);

            tmp.state
        }).collect();

    let result: u64 = set.iter().sum();

    println!("{} is the sum of every number reachable in at most three button presses", result);
}

fn solve2(microwave: &Microwave) {
    let n = microwave.buttons.len();
    let mut todo: VecDeque<(Microwave, usize)> = VecDeque::new();
    let mut seen: HashSet<u64> = HashSet::new();
    for i in 0..n {
        todo.push_back((microwave.clone(), i));
    }

    while let Some((state, button_index)) = todo.pop_front() {
        let mut next = state.clone();
        let button = next.buttons[button_index];
        next.press_button(&button);

        if !seen.contains(&next.state) {
            seen.insert(next.state);
            for i in 0..n {
                todo.push_back((next.clone(), i));
            }
        }

    }

    let result: u64 = seen.iter().sum();

    println!("{} is the sum of every number reachable in any number of button presses", result);
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Microwave {
    buttons: Vec<Button>,
    state: u64
}

impl Microwave {
    fn press_button(&mut self, button: &Button) {
        let my_max = 9999;

        match button {
            Button::Const(n) => {
                let candidate = self.state * 10 + n;
                if candidate <= my_max {
                    self.state = candidate
                }

            }

            Button::Multiply(n) => {
                let candidate = self.state * n;
                if candidate <= my_max {
                    self.state = candidate
                }
            }

            Button::Divide(n) => {
                self.state /= n;
            }

            Button::Replace(from, to) => {
                self.state = self.state
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse::<u64>()
                    .unwrap();
            }

            Button::Oct => {
                let candidate = format!("{:o}", self.state).parse().unwrap();
                if candidate <= my_max {
                    self.state = candidate
                }
            }

            Button::Bksp => {
                self.state /= 10
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Const(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Oct,
    Bksp,
}

fn parse(line: &str) -> Result<Vec<Button>, String> {
    let re = Regex::new(r"\[([^\[\]]*)\]").unwrap();

    re.captures_iter(line)
        .map(|cap| parse_button(&cap[1]))
        .collect()
}

fn parse_button(token: &str) -> Result<Button, String> {
    let invalid = || format!("Invalid button: [{}]", token);

    let parse_number = |s: &str| -> Result<u64, String> {
        if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
            return Err(invalid());
        }

        s.parse::<u64>().map_err(|_| invalid())
    };

    match token {
        "oct" => Ok(Button::Oct),
        "bksp" | "*bksp*" => Ok(Button::Bksp),

        s if s.starts_with('*') => {
            Ok(Button::Multiply(parse_number(&s[1..])?))
        }

        s if s.starts_with('/') => {
            Ok(Button::Divide(parse_number(&s[1..])?))
        }

        s if s.contains("->") => {
            let (from, to) = s.split_once("->").ok_or_else(invalid)?;

            if from.len() != 1 || to.len() != 1 {
                return Err(invalid());
            }

            Ok(Button::Replace(
                parse_number(from)? as u8,
                parse_number(to)? as u8,
            ))
        }

        s => Ok(Button::Const(parse_number(s)?)),
    }
}

fn read_input(filename: &String) -> io::Result<Microwave> {
    let file_in = File::open(filename)?;
    Ok(
        Microwave {
          buttons: parse(BufReader::new(file_in).lines().next().unwrap()?.as_str()).unwrap(),
          state: 0
        }
    )
}

