### Day 7

**Difficulty: /10**

**Time: 6hrs**

**Run Time:**

I added a `seen` map to keep track of which pieces I'm visiting in my DFS. I still seem to be getting stuck in infinite loops in part 2, but it's no longer panicking.  I think I need linear alegra...

### Day 6

**Difficulty: 7/10 ★★★★★★★☆☆☆**

**Time: 4hrs**

**Run Time: 2ms**

My starting idea was to start on the perimeter and circle inwards, peeling off one ring at a time until I reach the middle.

I started with `HashMap<&str, HashSet<&str>>` but moved it to `usize`, mostly due to later using a `[usize; 2]` for distance and id. Maybe could have been a tuple?  Definitely.

I had to copy ids to insert in both directions, with `.clone()`:

```rust
let mut ids = line
    .split(&['-', ','])
    .map(|id| id.parse::<usize>().expect("Node ID to be a number!"));
let start = ids.next().expect("start");

let mut copies = ids.clone();

nodes.entry(start).or_default().extend(ids);

for copy in copies {
    nodes.entry(copy).or_default().insert(start);
}
```

For the first ring, I'm treating nodes with fewer than four neighbours as the perimeter:

```rust
let mut perimeter: HashSet<usize> = nodes
    .iter()
    .filter_map(|(k, v)| if (v.len() < 4) { Some(*k) } else { None })
    .collect();
```

After marking the current ring visited, I swap the sets and keep moving inward while more than one node remains unvisited:

```rust
std::mem::swap(&mut next, &mut perimeter);
```

For part two, I use a BFS from nodes 1, 2 and 3 to the target, to get the distances; my impression was that I could triangulate the node based on that.  

The idea is that the target *SHOULD* sit at the intersection of all three sets:

```rust
let shared = one_coords
    .intersection(&two_coords)
    .filter(|x| thr_coords.contains(*x))
    .collect::<HashSet<_>>();
```

The example had one match, but the full input had 18.

After trying candidates, I found that the fourth one in that order was accepted. 

Otherwise, I'm not yet sure how to accurately determine which of the matched nodes (along a shared diagonal), is the correct coordinate.

I also updated `tup!` to support updating: `tup!(cur += d)`.

```rust
#[macro_export]
macro_rules! tup {
    // fun, this should come before op:tt so it matches first
    ($lhs:tt += $rhs:expr) => {{
        let (lhs, rhs) = (&mut $lhs, $rhs);
        lhs.0 += rhs.0;
        lhs.1 += rhs.1;
    }};
    ($lhs:tt $op:tt $rhs:tt) => {{
        let (lhs, rhs) = ($lhs, $rhs);
        (lhs.0 $op rhs.0, lhs.1 $op rhs.1)
    }};
}
```

### Day 5

**Difficulty: 4/10 ★★★★☆☆☆☆☆☆**

**Time: 3hrs**

**Run Time: 3.5ms**

Enums in rust were great for the input data:

```rust
enum Button<'a> {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(&'a str, &'a str),
    Oct,
    Bksp,
}
```

I didn't know how to get an octal, so I got chatgpt to give me a function.  These lifetimes on the slices are always a nuisance to setup.

Gist of the bfs was to store states as [presses, value], and add 0 to the HashSet immediately so we can filter out later presses that turn into 0.

```rust
// [presses, value]
let mut queue: VecDeque<[usize; 2]> = VecDeque::new();
let mut values = HashSet::from([0]);

// get 1st button presses before we start the loop
for button in buttons {
    queue.push_back([1, button.press(0)]);
}
```

Useful detail: `HashSet::insert` returns `true` when the value is new, so inserting also checks whether I've seen it already. Not sure if previous years I did that or not.

I thought today was straight forward, and actually spent too much time remembering enums, and fighting with borrowing and lifetimes.

### Day 4

**Difficulty: 3/10 ★★★☆☆☆☆☆☆☆**

**Time: 2hr**

**Run Time: 200ms**

For part one, I grouped the strings into smallest patterns first: testing groups of 2, then 3, etc:

```rust
let mut groups: Vec<String> = vec![String::new(); num];

pattern.chars().enumerate().for_each(|(i, c)| {
    groups[i % num].push(c);
});
```

Each group was valid if it contained at most one distinct character other than `?`.

```rust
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
```

I like working with `Option`, since it was easy to combine them back into a string while also checking for validity (otherwise `collect` returns `None`):

```rust
// collect requires all Options to be Some; otherwise returns None 
let all_valid: Option<String> = groups.iter()
    .map(|s| pattern_checker(s))
    .collect();

// here's that weird if let thing
if let Some(answer) = all_valid {
    return answer;
}
```

Today felt familiar, so I actually looked through old code for [Day 12 2023](https://github.com/bozdoz/advent-of-code-2023/blob/master/day-12/src/main.rs) where I did a bfs.  I didn't want to do that today, and am glad I didn't have to.

### Day 3

**Difficulty: 2/10 ★★☆☆☆☆☆☆☆☆**

**Time: 1hr**

**Run Time: ~12ms**

For part one, I looked for two `#` characters in the same row, then checked that same distance below both for the other two corners.

For part two, I searched a slightly smaller box to the right and below from the found '#'. Once I had a pair of corners, I rotated the difference between them to find the remaining corners.  Just eyeballing it, I realized the rotation was just `(diff.1, -diff.0)`:

```rust
// transposed!
diff = (diff.1, -diff.0);
cur = tup!(cur + diff);
```

`tup!` is my macro for tuple math from 2024.

TIL a `return` inside a block expression returns from the whole function, but seemingly only after the outer block. I also couldn't adjust this by adding a block expression label and breaking with `break 'label value`; again, not sure why.

I had to use a labelled loop and break, which I find awful:

```rust
if grid.get(cur) != Some(&'#') {
    continue 'iter;
}
```

I also would have liked to only store the '#' parts as it would mean less to iterate, but I leveraged 2024's `Grid` functions, which helped me solve part 1 in 10 min, so that's still great.

I thought today was very straightforward; really the challenge was coming up with the rotation concept, which seemed simple.

### Day 2

**Difficulty: 1/10 ★☆☆☆☆☆☆☆☆☆**

**Time: 30min**

**Run Time: 132µs**

The colour sequence loops, so I didn't need to build the full path. I just calculated the distance between each pair of characters. If the next colour was behind the current one—or the same colour—I added a full loop of six to the difference.

```rust
let step = Color::from_char(c) as isize;
let inc = {
    let next = step - cur;

    if next > 0 {
        next
    } else {
        6 + next
    }
};

steps += inc;
cur = step;
```

I used a `Color` enum to represent the sequence, though converting lowercase characters into enum values felt annoying. It meant writing out a `match` arm for every colour. I also ran into trouble with newline characters in the input. Adding a catch-all `panic!` to the match finally showed me what unexpected character was coming through, and trimming the input handled the trailing newline.

```rust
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
```

Part two mostly came down to sorting: `r` always goes first, and the other colours go in reverse enum order. I think this was my first time using `sort_by`. The closure used a `match` on the pair of characters, with guards for the special `r` cases. I thought it was fairly readable.

```rust
chars.sort_by(|a, b| match (a, b) {
    (&a, _) if a == 'r' => Ordering::Less,
    (_, &b) if b == 'r' => Ordering::Greater,
    (&a, &b) => (Color::from_char(b) as usize).cmp(&(Color::from_char(a) as usize)),
    _ => Ordering::Equal
});
```

### Day 1

**Difficulty: 2/10 ★★☆☆☆☆☆☆☆☆**

**Time: 1hr**

**Run Time: 250µs**

Few things I remembered:

- `println!`
- Rust idiom is chain all the methods always
- `.fold`
- borrow everything: `&data`
- `let mut` for changing data

Few things I forgot:

- `.lines` (chef's kiss)
- Ranges: `0..3` (wonderful)

Tried:

```rust
// brutal; `by_ref` prevents `take` from owning `values`
let mut top: Vec<(&str, i32)> = values
        .by_ref()
        .take(3)
        .collect();
```

But that is unordered.  Need to go back to:

```rust
let mut top = vec![("", 0); 3];
```

Or, after part 2, including Ordering:

```rust
    // gt needs 0, lt needs max
    let initial = {
        if ordering == Ordering::Greater {
            0
        } else {
            i32::MAX
        }
    };
    let mut top = vec![("", initial); 3];
```

Don't think I'd used `rotate_right` before, but I was trying to figure out how to shift all items in an array of 3 items, and that worked great.

Started strong by creating a helper function that returns an `Iterator`, so that each part is pretty lean, and doesn't need creating a bunch of intermediate arrays.
