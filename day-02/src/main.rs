#![allow(unused)]

use std::{ cmp::Ordering, fs, time::Instant };
use lib::get_part;

enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            other => panic!("WHOA, newline? something else? {other:?}")
        }
    }
}

// stream is endless roygbv repeating
fn part_one(input: &str) -> usize {
    // increments
    let mut steps = 0;
    // increment mod 6
    let mut cur = Color::R as isize;

    for c in input.trim().chars() {
        let step = Color::from_char(c) as isize;
        // dbg!(step, cur);
        let inc = {
            let next = step - cur;

            if next > 0 {
                // advancing
                next
            } else {
                // same char or behind needs looping
                6 + next
            }
        };

        // println!("{} {}", c, inc);
        steps += inc;
        cur = step;
    }

    steps as usize
}

// sort is: R is always first, 
// then needs reverse order of the enum above
fn program_sort(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by(|a, b| match (a, b) {
        (&a, _) if a == 'r' => Ordering::Less,
        (_, &b) if b == 'r' => Ordering::Greater,
        (&a, &b) => (Color::from_char(b) as usize).cmp(&(Color::from_char(a) as usize)),
        _ => Ordering::Equal
    });

    // println!("{:?}", chars);

    chars.into_iter().collect()
}

fn part_two(input: &str) -> usize {
    let sorted = program_sort(input.trim());

    part_one(&sorted)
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
    fn test_part_one() {
        let ans = part_one(EXAMPLE);

        assert_eq!(ans, 16);
    }

    #[test]
    fn test_more_part_one() {
        assert_eq!(part_one("roygbv"), 11);   
        assert_eq!(part_one("vbgyor"), 30);   
        assert_eq!(part_one("vvvvvv"), 35);   
    }

    #[test]
    fn test_program_sort() {
        assert_eq!(program_sort("rybryb"), "rrbbyy");
        assert_eq!(program_sort("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), 32);
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}
