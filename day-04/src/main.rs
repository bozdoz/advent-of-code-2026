#![allow(unused)]

use std::{ collections::HashSet, fs, time::Instant };
use lib::get_part;

// valid if pat doesn't have more than one unique char other than '?'
fn pattern_checker(pat: &str) -> Option<char> {
    let mut letters = pat.chars();
    let mut c: char = letters.next().expect("first letter");

    // not sure if this is more performant than 
    // a hashset and a check for two chars
    for letter in letters {
        if letter == '?' {
            continue
        }
        if c != '?' && letter != c {
            // two chars are invalid
            return None
        }
        c = letter;
    }

    Some(c)
}

fn pattern_finder(pat: &str) -> String {
    // not sure if it's worth an initial check for the full pattern (maybe all ?)

    // try to match in groups of 2,3,4... stopping when all are valid
    for num in 1..pat.len() {
        let mut groups: Vec<String> = vec![String::new(); num];
    
        pat.chars().enumerate().for_each(|(i, c)| {
            groups[i % num].push(c);
        });

        // collect requires all Options to be Some; otherwise returns None 
        let all_valid: Option<String> = groups.iter()
            .map(|s| pattern_checker(s))
            .collect();
    
        if let Some(answer) = all_valid {
            return answer;
        }
    }

    // default is full string
    return String::from(pat);
}

fn part_one(input: &str) -> usize {
    input.trim()
        .lines()
        .map(|pat| pattern_finder(pat).len())
        .sum()
}

fn part_two(input: &str) -> usize {
    let merged_lines: String = input.trim().lines().collect();

    pattern_finder(&merged_lines).len()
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

    #[test]
    fn test_pattern_checker() {
        assert_eq!(pattern_checker("vr"), None);
        assert_eq!(pattern_checker("?r"), Some('r'));
        assert_eq!(pattern_checker("oooo"), Some('o'));
    }

    #[test]
    fn test_pattern_finder() {
        assert_eq!(pattern_finder("rgbrgbrgbr"), String::from("rgb"));
    }

    const EXAMPLE: &str = include_str!("./example.txt");

    #[test]
    fn test_part_one() {
        let ans = part_one(EXAMPLE);

        assert_eq!(ans, 16);
    }

    const EXAMPLE_TWO: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part_two() {
        let ans = part_two(EXAMPLE_TWO);

        assert_eq!(ans, 16);
    }
}
