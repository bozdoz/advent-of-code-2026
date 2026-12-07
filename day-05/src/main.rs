#![allow(unused)]

use lib::get_part;
use std::{
    collections::{HashSet, VecDeque},
    fs,
    time::Instant,
};

// love enums in Rust
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Button<'a> {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(&'a str, &'a str),
    Oct,
    Bksp,
}

// chatgpt
fn to_octal(mut n: usize) -> usize {
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        result += (n % 8) * place;
        n /= 8;

        if n > 0 {
            place *= 10;
        }
    }

    result
}

// could just be a function, but who knows
impl<'a> Button<'a> {
    fn new(input: &'a str) -> Vec<Self> {
        let mut out = vec![];

        for item in input.split_whitespace() {
            out.push(match (item) {
                "[oct]" => Self::Oct,
                "[bksp]" => Self::Bksp,
                a if a.contains("*") => {
                    Self::Mul(item[2..3].parse().expect("multiple or something"))
                }
                a if a.contains("/") => {
                    Self::Div(item[2..3].parse().expect("multiple or something"))
                }
                a if a.contains("->") => {
                    let x = &item[1..2];
                    let y = &item[4..5];

                    Self::Replace(x, y)
                }
                _ => Self::Append(item[1..2].parse().expect("a 9 or something")),
            })
        }

        out
    }

    fn press(&self, current: usize) -> usize {
        let val = match self {
            Self::Append(x) => current * 10 + x,
            Self::Mul(x) => current * x,
            Self::Div(x) => current / x,
            Self::Replace(x, y) => current
                .to_string()
                .replace(x, y)
                .parse()
                .expect("replace to work"),
            Self::Oct => to_octal(current),
            Self::Bksp => {
                if current == 0 {
                    0
                } else {
                    current / 10
                }
            }
        };

        // accepts only 4 digits
        if val > 9999 { current } else { val }
    }
}

// some struggles here with cloning
fn bfs(buttons: &Vec<Button>, goal: usize) -> HashSet<usize> {
    let button_len = buttons.len();
    // [presses, value]
    // really glad I didn't have to debug this at all: no need for array of buttons
    let mut queue: VecDeque<[usize; 2]> = VecDeque::new();
    let mut values = HashSet::from([0]);

    // press initial button to avoid checking for 0 next check
    for button in buttons {
        queue.push_back([1, button.press(0)]);
    }

    while let Some(state) = queue.pop_front() {
        if values.insert(state[1]) {
            // finished check
            if state[0] == goal {
                continue;
            }
            // press every button
            for button in buttons {
                queue.push_back([state[0] + 1, button.press(state[1])]);
            }
        }
    }

    values
}

fn part_one(input: &str) -> usize {
    let buttons = Button::new(input);

    bfs(&buttons, 3).iter().sum()
}

fn part_two(input: &str) -> usize {
    let buttons = Button::new(input);

    bfs(&buttons, 999_999).iter().sum()
}

fn main() {
    let (one, two) = get_part();
    let start = Instant::now();
    let data = fs::read_to_string("./src/input.txt").unwrap();

    if one {
        let now = Instant::now();
        let ans = part_one(&data);
        println!("Part one: {:?} {:?}", ans, now.elapsed());
    }

    if two {
        let now = Instant::now();
        let ans = part_two(&data);
        println!("Part two: {:?} {:?}", ans, now.elapsed());
    }

    println!("Time: {:?}", start.elapsed())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("./example.txt");

    #[test]
    fn test_parse() {
        let ans = Button::new(EXAMPLE);

        assert_eq!(
            ans,
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace("1", "9"),
                Button::Oct,
                Button::Bksp,
            ]
        )
    }

    #[test]
    fn test_part_one() {
        let ans = part_one(EXAMPLE);

        assert_eq!(ans, 4268);
    }

    #[test]
    fn test_part_two() {
        let ans = part_two(EXAMPLE);

        assert_eq!(ans, 35332647);
    }
}
