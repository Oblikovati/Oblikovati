// SPDX-License-Identifier: GPL-2.0-only
//! The dashes of a line type that the sketch has from a definition file (#4430).
//!
//! The standard line types keep their size on the screen after a zoom, thus these do the same.

/// The shortest dash or gap of a pattern, in screen pixels. A definition file has no unit: the same
/// type has lengths in inches in one file and in millimeters in another one.
const SHORTEST_PIXELS: f64 = 6.0;
/// A near view of a long curve gets longer dashes and not more of them.
const MAXIMUM_CELLS: f64 = 4096.0;

type Path = Vec<[f64; 2]>;

/// Divide `paths` into the dashes and the dots of `pattern`: a positive length is a dash, a
/// negative one is a gap, and zero is a dot. `pixel` is the size of a screen pixel in the sketch.
/// A pattern without a gap keeps the complete paths.
///
/// # Example
/// `dashes(&[vec![[0.0, 0.0], [3.0, 0.0]]], &[1.0, -0.5], 0.1)` starts with the dash from 0 to 1.2.
pub(super) fn dashes(paths: &[Path], pattern: &[f64], pixel: f64) -> Vec<Path> {
    let lengths = pattern.iter().map(|length| length.abs());
    let shortest = lengths.clone().filter(|length| *length > 0.0);
    let shortest = shortest.fold(f64::INFINITY, f64::min);
    if !pattern.iter().any(|length| *length < 0.0) || pixel <= 0.0 {
        return paths.to_vec();
    }
    let period: f64 = lengths.sum();
    let longest = paths.iter().map(|path| length_of(path)).fold(0.0, f64::max);
    let scale = (SHORTEST_PIXELS * pixel / shortest).max(longest / (MAXIMUM_CELLS * period));
    let cells: Vec<Cell> = pattern.iter().map(|at| cell(*at, scale, pixel)).collect();
    let divided = paths.iter().flat_map(|path| divide(path, &cells));
    divided.collect()
}

/// A length of the pattern in the sketch, and whether the view shows it.
type Cell = (f64, bool);

/// A dot is one pixel long, because a line without a length is not visible.
fn cell(length: f64, scale: f64, pixel: f64) -> Cell {
    match length == 0.0 {
        true => (pixel, true),
        false => (length.abs() * scale, length > 0.0),
    }
}

fn length_of(path: &[[f64; 2]]) -> f64 {
    path.windows(2).map(|ends| distance(ends[0], ends[1])).sum()
}

fn distance([x, y]: [f64; 2], [to_x, to_y]: [f64; 2]) -> f64 {
    (to_x - x).hypot(to_y - y)
}

fn divide(path: &[[f64; 2]], cells: &[Cell]) -> Vec<Path> {
    let mut pen = Pen::new(cells);
    for ends in path.windows(2) {
        pen.draw(ends[0], ends[1]);
    }
    pen.lift();
    pen.done
}

/// Goes along a path and keeps the parts that the pattern shows.
struct Pen<'a> {
    cells: &'a [Cell],
    at: usize,
    /// The part of the present cell that is not used yet.
    left: f64,
    open: Path,
    done: Vec<Path>,
}

impl<'a> Pen<'a> {
    fn new(cells: &'a [Cell]) -> Self {
        Self {
            cells,
            at: 0,
            left: cells[0].0,
            open: Path::new(),
            done: Vec::new(),
        }
    }

    fn draw(&mut self, from: [f64; 2], to: [f64; 2]) {
        let length = distance(from, to);
        let place = |along: f64| [0, 1].map(|i| from[i] + (to[i] - from[i]) * along / length);
        let mut along = 0.0;
        while length - along > self.left {
            let start = place(along);
            along += self.left;
            self.mark(start, place(along));
            self.next_cell();
        }
        if length > along {
            self.mark(place(along), to);
            self.left -= length - along;
        }
    }

    fn mark(&mut self, from: [f64; 2], to: [f64; 2]) {
        if !self.cells[self.at].1 {
            return;
        }
        if self.open.is_empty() {
            self.open.push(from);
        }
        self.open.push(to);
    }

    fn next_cell(&mut self) {
        self.lift();
        self.at = (self.at + 1) % self.cells.len();
        self.left = self.cells[self.at].0;
    }

    fn lift(&mut self) {
        if !self.open.is_empty() {
            self.done.push(std::mem::take(&mut self.open));
        }
    }
}

#[cfg(test)]
#[path = "line_pattern_tests.rs"]
mod tests;
