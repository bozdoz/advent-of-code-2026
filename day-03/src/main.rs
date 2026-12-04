#![allow(unused)]

use std::{ time::Instant, fs };
use lib::{Grid, get_part, tup};

fn part_one(input: &str) -> usize {
    let grid = Grid::new_with_chars(input);

    let mut squares = 0;

    for row in 0..grid.height {
        for col in 0..grid.width {
            if let Some('#') = grid.get((row, col)) {
                // iterate the rest of the row for more
                for c in col+1..grid.width {
                    if let Some('#') = grid.get((row, c)) {
                        let size = c - col;
                        let bl = (row+size, col);
                        let br = (row+size, col+size);

                        // check the same distance vertically for both:
                        if let Some('#') = grid.get(bl) && 
                           let Some('#') = grid.get(br) {
                            squares += 1; 
                        }
                    }
                }
            }
        }
    }

    squares
}

fn part_two(input: &str) -> usize {
    let grid = Grid::new_with_chars(input);

    let mut squares = 0;

    for row in 0..grid.height {
        for col in 0..grid.width {
            if grid.get((row, col)) == Some(&'#') {
                // search right and down, not left or up
                for i in row..grid.height-1 {
                    'iter: for j in col+1..grid.width {
                        if grid.get((i, j)) == Some(&'#') {
                            // NOTE: I wanted a block expression, but it wouldn't work...

                            // rotate and check same distance in every direction
                            let mut cur = (i, j);
                            let mut diff = tup!(cur - (row, col));

                            // (4, 2) turns into 2 iterations:
                            // (2, -4)
                            // (-4, -2)
                            // rotate is transposed * (1, -1)
                            for _ in 0..2 {
                                // println!("{:?}", diff);
                                // transposed
                                diff = (diff.1, -diff.0);
                                cur = tup!(cur + diff);
                                
                                if grid.get(cur) != Some(&'#') {
                                    continue 'iter;
                                }
                            }
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    // this line wasn't being hit when returning from within a block expression
    // println!("final squares: {}", squares);

    squares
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

        assert_eq!(ans, 5);
    }

    const EXAMPLE_SIMPLE: &str =
"....#..
.......
#......
.......
......#
.......
..#....";

    #[test]
    fn test_part_two_simple() {
        let ans = part_two(EXAMPLE_SIMPLE);

        // I had a return within an expression block
        // and TIL this runs into issues
        // println!("huh {}", ans);

        assert_eq!(ans, 1);
    }

    const EXAMPLE_TWO: &str = 
"#.###
.##.#
##.##
.#.#.
.##.#";

    #[test]
    fn test_part_two() {
        let ans = part_two(EXAMPLE_TWO);

        assert_eq!(ans, 5);
    }
}
