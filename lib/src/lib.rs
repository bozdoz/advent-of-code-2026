use std::env;

pub fn get_part() -> (bool, bool) {
    let args = env::args().skip(1);

    let mut hasone = false;
    let mut hastwo = false;

    for arg in args {
        if arg.contains(&String::from("one")) {
            hasone = true;
        }
        if arg.contains(&String::from("two")) {
            hastwo = true;
        }
    }

    if !hasone && !hastwo {
        // run them both by default
        hasone = true;
        hastwo = true;
    }

    (hasone, hastwo)
}

// (r, c) differences, clockwise
pub const DIRS: [(isize, isize); 4] = [
    (-1, 0), // top
    (0, 1),  // right
    (1, 0),  // bottom
    (0, -1), // left
];

#[derive(Debug)]
pub struct Grid<T = char> {
    pub cells: Vec<Vec<T>>,
    pub height: isize,
    pub width: isize,
}

impl<T> Grid<T> {
    fn _get_grid(data: &str, mapper: impl FnMut(&str) -> Vec<T>) -> Self {
        let cells: Vec<_> = data.lines().map(mapper).collect();

        // surprisingly not valid if added directly to the `Self` block below
        let height = cells.len() as isize;
        let width = cells[0].len() as isize;

        Self {
            cells,
            height,
            width,
        }
    }
}

impl Grid<char> {
    pub fn new_with_chars(data: &str) -> Self {
        Grid::_get_grid(data, |l| l.chars().collect::<Vec<_>>())
    }
}

impl Grid<u32> {
    pub fn new_with_u32(data: &str) -> Self {
        Grid::_get_grid(data, |l| {
            l.chars().filter_map(|c| c.to_digit(10)).collect::<Vec<_>>()
        })
    }
}

// NOTE: if I wanted to dereference this, I could do:
// where T: Copy, T: Clone
// Or maybe also:
// where T: Copy + Clone
impl<T> Grid<T> {
    pub fn get(&self, pos: (isize, isize)) -> Option<&T> {
        if pos.0 < 0 || pos.1 < 0 || pos.0 >= self.height || pos.1 >= self.width {
            return None;
        }

        Some(&self.cells[pos.0 as usize][pos.1 as usize])
    }

    /** reduces all the nesting in enumerating rows and columns */
    pub fn iter(&self) -> impl Iterator<Item = (usize, usize, &T)> {
        self.cells
            .iter()
            .enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, cell)| (r, c, cell)))
    }
}

// Parenthesize compound operands so each matches a single token tree.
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

/// Extract fields separated by literal strings. `str` borrows a slice of the
/// input and `isize` parses a signed integer. A missing separator or invalid
/// integer returns `None`.
///
/// ```
/// use lib::scan;
///
/// let line = "B is +17,-161 from A";
/// assert_eq!(
///     scan!(line, str " is " isize "," isize " from " str),
///     Some(("B", 17, -161, "A")),
/// );
/// ```
///
/// @author Codex
#[macro_export]
macro_rules! scan {
    ($input:expr, $($pattern:tt)+) => {{
        let input: &str = $input;
        (|| $crate::scan!(@fields input; (); $($pattern)+))()
    }};
    (@fields $input:ident; ($($fields:ident,)*); $kind:ident $separator:literal $($rest:tt)+) => {{
        let (field, remaining) = $input.split_once($separator)?;
        let field = $crate::scan!(@parse $kind, field);
        $crate::scan!(@fields remaining; ($($fields,)* field,); $($rest)+)
    }};
    (@fields $input:ident; ($($fields:ident,)*); $kind:ident) => {
        Some(($($fields,)* $crate::scan!(@parse $kind, $input),))
    };
    (@parse str, $field:ident) => {
        $field
    };
    (@parse isize, $field:ident) => {
        $field.parse::<isize>().ok()?
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_scan_signed_offsets() {
        let line = "B is +17,-161 from A";
        assert_eq!(
            scan!(line, str " is " isize "," isize " from " str),
            Some(("B", 17, -161, "A")),
        );
    }

    #[test]
    fn test_tup_add() {
        assert_eq!(tup!((1, 2) + (2, 3)), (3, 5));
    }

    #[test]
    fn test_tup_add_assign() {
        let mut cur = (3, 5);
        let d = (-1, 2);

        tup!(cur += d);

        assert_eq!(cur, (2, 7));
    }

    #[test]
    fn test_struct_mul() {
        struct State {
            position: (isize, isize),
        }
        let a = State { position: (3, 5) };

        assert_eq!(tup!((a.position) * (2, 3)), (6, 15));
    }

    #[test]
    fn test_tup_evaluates_each_operand_once() {
        let mut lhs_calls = 0;
        let mut rhs_calls = 0;
        let mut lhs = || {
            lhs_calls += 1;
            (lhs_calls, lhs_calls * 10)
        };
        let mut rhs = || {
            rhs_calls += 1;
            (rhs_calls * 2, rhs_calls * 20)
        };

        assert_eq!(tup!((lhs()) + (rhs())), (3, 30));
        assert_eq!((lhs_calls, rhs_calls), (1, 1));
    }
}
