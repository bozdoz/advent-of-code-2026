#![allow(unused)]

use std::{ cmp::Ordering, collections::HashMap, fs, time::Instant };
use lib::get_part;

fn get_ordered(input: &str, ordering: Ordering) -> impl Iterator<Item = usize> {
    let mut counts = HashMap::new();
    
    input.lines().for_each(|x| {
        counts.entry(x)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    });
    
    // gt needs 0, lt needs max
    let initial = {
        if ordering == Ordering::Greater {
            0
        } else {
            i32::MAX
        }
    };
    let mut top = vec![("", initial); 3];
    
    // println!("{:?}", &counts);
    
    for count in counts {
        for i in 0..3 {
            if count.1.cmp(&top[i].1) == ordering {
                // shift all values right
                top[i..].rotate_right(1);
                top[i] = count;
                break;
            }
        }
    }

    // println!("{:?}", top);
    top.into_iter().map(|x| {
        x.0.parse::<usize>().expect("Thought it was a number")
    })
}

fn part_one(input: &str) -> usize {
    get_ordered(input, Ordering::Greater)
        .fold(1, |acc, x| {
            acc * x
        })
}

fn part_two(input: &str) -> usize {
    get_ordered(input, Ordering::Less)
        .fold(1, |acc, x| {
            acc * x
        })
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

        assert_eq!(ans, 186_276);
    }

    #[test]
    fn test_part_two() {
        let ans = part_two(EXAMPLE);

        assert_eq!(ans, 193_050);
    }
}
