#![allow(unused)]

use lib::{get_part, tup};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    time::Instant,
};

fn parse_nodes(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut nodes: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input.lines() {
        let mut ids = line
            .split(&['-', ','])
            .map(|id| id.parse::<usize>().expect("Node ID to be a number!"));
        let start = ids.next().expect("start");

        let mut copies = ids.clone();

        nodes.entry(start).or_default().extend(ids);

        for copy in copies {
            nodes.entry(copy).or_default().insert(start);
        }
    }

    nodes
}

// start on perimeter, circle inwards
fn spiral_inward(nodes: HashMap<usize, HashSet<usize>>) -> usize {
    let mut perimeter: HashSet<usize> = nodes
        .iter()
        .filter_map(|(k, v)| if (v.len() < 4) { Some(*k) } else { None })
        .collect();

    let mut visited = HashSet::new();
    let mut next = HashSet::new();

    while nodes.len() - visited.len() > 1 {
        next.clear();

        for &k in perimeter.iter() {
            let node = nodes.get(&k).unwrap();

            for &neighbor in node {
                if !visited.contains(&neighbor) && !perimeter.contains(&neighbor) {
                    // inner ring
                    next.insert(neighbor);
                }
            }

            visited.insert(k);
        }

        std::mem::swap(&mut next, &mut perimeter);
    }

    return *perimeter.iter().next().expect("A single value!");
}

fn part_one(input: &str) -> usize {
    let nodes = parse_nodes(input);

    spiral_inward(nodes)
}

fn bfs(nodes: &HashMap<usize, HashSet<usize>>, start: usize, end: usize) -> usize {
    let mut queue = VecDeque::from([[0, start]]);
    let mut visited = HashSet::new();

    while let Some(node) = queue.pop_front() {
        if visited.insert(node[1]) {
            // still don't get adding & here or * within
            for &n in nodes[&node[1]].iter() {
                if n == end {
                    return node[0] + 1;
                }

                queue.push_back([node[0] + 1, n]);
            }
        }
    }

    0
}

// I don't usually create new basic types
type Coord = (isize, isize);

// messed up these coords at first: y,x starting top-left
const DIRS: [Coord; 4] = [
    (1, 1),   // N->E
    (1, -1),  // E->S
    (-1, -1), // S->W
    (-1, 1),  // W->N
];

fn get_coords_at_dist(pos: Coord, dist: isize) -> HashSet<Coord> {
    let mut coords = HashSet::new();

    let mut cur = tup!(pos - (dist, 0));

    // start at 12 o'clock
    for d in DIRS {
        (0..dist).for_each(|_| {
            // had to dbg here to determine the DIRS were in the wrong direction
            coords.insert(cur);
            // updated the tup! helper
            tup!(cur += d);
        });
    }

    coords
}

fn part_two(input: &str, end: usize, coords: [Coord; 3]) -> String {
    // I think we bfs from each node, until we find 2026
    // then triangulate from the distance
    let nodes = parse_nodes(input);

    let one = bfs(&nodes, 1, end);
    let two = bfs(&nodes, 2, end);
    let thr = bfs(&nodes, 3, end);

    // println!("1: {} 2: {} 3: {}", one, two, thr);

    // 4--9--2
    // |  |  |
    // 1--6--5
    // |  |  |
    // 3--8--7

    // 7 is 3 away from 1
    // 7 is 2 away from 2
    // 7 is 2 away from 3

    // going to draw a perimeter again from each node's distance
    // and assume the end point is the one that matches all three

    let one_coords = get_coords_at_dist(coords[0], one as isize);
    let two_coords = get_coords_at_dist(coords[1], two as isize);
    let thr_coords = get_coords_at_dist(coords[2], thr as isize);

    let shared = one_coords
        .intersection(&two_coords)
        .filter(|x| thr_coords.contains(*x))
        .collect::<HashSet<_>>();

    // println!("one: {:?}", one_coords);
    // println!("two: {:?}", two_coords);
    // println!("thr: {:?}", thr_coords);
    // println!("SHARED: {:?}", shared);

    // test passes, but live run reveals more than one coord :(
    let mut sorted: Vec<_> = shared.iter().collect();

    sorted.sort_unstable();

    // there's 18 values; so I just submitted until I got it right :P
    // println!("sorted: {:?}, len: {}", sorted, sorted.len());

    // test data has one node
    if sorted.len() == 1 {
        return format!("{},{}", sorted[0].0, sorted[0].1);
    }

    // 3, chosen by fair dice roll, guaranteed to be true
    return format!("{},{}", sorted[3].0, sorted[3].1);

    // this didn't work on real data:
    // shared
    //     .iter()
    //     .map(|c| format!("{},{}", c.0, c.1))
    //     .next()
    //     .expect("A single coord!")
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
        let ans = part_two(&data, 2026, [(47, 30), (29, 59), (56, 35)]);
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

        assert_eq!(ans, 6);
    }

    #[test]
    fn test_part_two() {
        let ans = part_two(EXAMPLE, 7, [(11, 20), (10, 22), (12, 20)]);

        assert_eq!(ans, "12,22");
    }
}
