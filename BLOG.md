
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
