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