#![allow(unused)]

use lib::{get_part, scan, tup};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    time::Instant,
};

type Coord = (isize, isize);

// Part 2: swapped Exact(Coord) with Piece.coord as Option<Coord>
#[derive(Debug, PartialEq, Eq, Hash)]
enum Clue<'a> {
    Indirect(Coord, &'a str),
    Between(&'a str, &'a str),
    // part 2, transposed from Between
    Extrapolated(&'a str, &'a str),
}

#[derive(PartialEq, Eq, Hash, Default)]
struct Piece<'a> {
    coord: Option<Coord>,
    // TODO: In part 2, collect and resolve multiple clues per piece.
    clues: Vec<Clue<'a>>,
}

impl<'a> Piece<'a> {
    fn with_clue(clue: Clue<'a>) -> Self {
        Self {
            coord: None,
            clues: vec![clue],
        }
    }
}

fn parse(input: &str) -> HashMap<&str, Piece<'_>> {
    let mut pieces = HashMap::new();

    // I vibe-coded a scan! macro because I don't love parsing strings
    // and I miss using Go's fmt.Sscanf which could do this so much easier
    for line in input.lines() {
        match line {
            (x) if x.contains("from") => {
                let (key, y, x, from) =
                    scan!(x, str " is " isize "," isize " from " str).expect("From format");

                // TODO: we're not checking for multiple clues
                pieces.insert(key, Piece::with_clue(Clue::Indirect((y, x), from)));
            }
            (x) if x.contains("between") => {
                let (key, a, b) =
                    scan!(x, str " is between " str " and " str).expect("Between format");

                pieces.insert(key, Piece::with_clue(Clue::Between(a, b)));
            }
            _ => {
                let (key, y, x) =
                    scan!(line, str " is at " isize "," isize).expect("Direct format");

                pieces.insert(
                    key,
                    Piece {
                        coord: Some((y, x)),
                        clues: Vec::new(),
                    },
                );
            }
        }
    }

    pieces
}

fn dfs<'a>(
    pieces: &HashMap<&str, Piece<'a>>,
    target: &'a str,
    seen: &mut HashMap<&'a str, Option<Coord>>,
) -> Option<Coord> {
    // keep track of loops
    if let Some(visited) = seen.get(target) {
        return *visited;
    }

    seen.insert(target, None);

    let piece = pieces
        .get(target)
        .unwrap_or_else(|| panic!("Missing {target}"));

    // TIL eprintln for finding infinite loops
    // eprintln!("dfs({target})");

    if piece.coord.is_some() {
        // missed adding this :( codex found it
        seen.insert(target, piece.coord);
        return piece.coord;
    }

    // TODO: iterate all clues
    for clue in piece.clues.iter() {
        let val: Option<Coord> = match clue {
            Clue::Indirect(c, a) => {
                let a = dfs(pieces, a, seen);

                if let Some(a) = a {
                    let val = Some(tup!(c + a));

                    // save memo
                    seen.insert(target, val);

                    return val;
                }

                None
            }
            Clue::Between(a, b) => {
                let Some(a) = dfs(pieces, a, seen) else {
                    continue;
                };
                let Some(b) = dfs(pieces, b, seen) else {
                    continue;
                };

                // if let Some(a) = a
                //     && let Some(b) = b
                let min_y = a.0.min(b.0);
                let min_x = a.1.min(b.1);
                let max_y = a.0.max(b.0);
                let max_x = a.1.max(b.1);

                let val = Some((min_y + (max_y - min_y) / 2, min_x + (max_x - min_x) / 2));

                // save memo
                seen.insert(target, val);

                return val;
            }
            // part 2
            Clue::Extrapolated(a, b) => {
                let Some(a) = dfs(pieces, a, seen) else {
                    continue;
                };
                let Some(b) = dfs(pieces, b, seen) else {
                    continue;
                };

                // 9, 10
                // 10+10-9==11
                // 10, 9
                // 9+9-10==8
                let val = Some((b.0 * 2 - a.0, b.1 * 2 - a.1));

                // save memo
                seen.insert(target, val);

                return val;
            }
        };

        if val.is_some() {
            return val;
        }
    }

    // couldn't find it; remove for next iteration; codex found this
    seen.remove(target);

    None
}

// part 2 needs some reverse rules
// I hate lifetime specifiers...
fn parse_with_extra(input: &str) -> HashMap<&str, Piece<'_>> {
    let mut pieces = parse(input);

    for line in input.lines() {
        match line {
            // FROM can just be reversed
            (x) if x.contains("from") => {
                let (key, y, x, from) =
                    scan!(x, str " is " isize "," isize " from " str).expect("From format");

                // TODO: append to array!
                // I messed this up too...
                // if !pieces.contains_key(from) {
                // reverse direction with negative
                // and swap from/key
                pieces
                    .entry(from)
                    .or_default()
                    .clues
                    .push(Clue::Indirect((-y, -x), key));
            }
            // BETWEEN turns into two points extrapolate to the other
            (x) if x.contains("between") => {
                let (key, a, b) =
                    scan!(x, str " is between " str " and " str).expect("Between format");

                // a -- ? -- b
                // gives us both:
                // ? -- x -- b
                // and
                // a -- x -- ?
                pieces
                    .entry(a)
                    .or_default()
                    .clues
                    .push(Clue::Extrapolated(b, key));
                pieces
                    .entry(b)
                    .or_default()
                    .clues
                    .push(Clue::Extrapolated(a, key));
            }
            _ => {
                // ignore direct
            }
        }
    }

    return pieces;
}

fn part_one(input: &str) -> String {
    let pieces = parse(input);
    let mut seen: HashMap<&str, Option<Coord>> = HashMap::new();

    let ans = dfs(&pieces, "SHOVEL", &mut seen);

    if let Some(ans) = ans {
        return format!("{},{}", ans.0, ans.1);
    }

    format!("Nope...")
}

// TODO: maybe I need linear algebra and matrices
fn part_two(input: &str) -> String {
    let pieces = parse_with_extra(input);
    let mut seen: HashMap<&str, Option<Coord>> = HashMap::new();

    // X is between CHDVH and MRDNCR
    // but those two are merely referenced; no coordinates given
    // BH is -17,+197 from CHDVH
    // WJWTR is between MRDNCR and DF
    // MSMV is between DF and CBF
    let ans = dfs(&pieces, "X", &mut seen);

    if let Some(ans) = ans {
        return format!("{},{}", ans.0, ans.1);
    }

    format!("Nope...")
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

        assert_eq!(ans, "10185,13797");
    }
}
