// SPDX-License-Identifier: GPL-2.0-only
//! The control vertices (CVs) of one surface or curve as a grid, and the groups of CVs that one
//! pick takes: a hull segment, a hull face, a hull row, or the ring around a selection (#4405).

use std::collections::BTreeSet;

const PREFIX: &str = "cv:";
const EDIT_POINT: &str = "ep:";
/// tol:contact - two rows of CVs at one place (cm) are the two sides of a seam.
const SEAM_GAP_CM: f64 = 1e-6;

/// A row and a column of the grid. A curve has only the row 0.
pub(super) type Cell = [usize; 2];
pub(super) type Place = [f64; 3];

#[derive(Clone, Debug, PartialEq)]
pub(super) struct CvNet {
    /// The keys of the body and of its face or edge.
    owner: [String; 2],
    /// The start of the text of its items.
    prefix: &'static str,
    size: Cell,
    /// The last row (column) is at the same place as the first one.
    closed: [bool; 2],
    places: Vec<Place>,
}

impl CvNet {
    /// `None` when the number of the places is not the size of the grid.
    pub(super) fn new(owner: [String; 2], size: Cell, places: Vec<Place>) -> Option<Self> {
        if places.is_empty() || size[0] * size[1] != places.len() {
            return None;
        }
        let mut net = Self {
            owner,
            prefix: PREFIX,
            size,
            closed: [false; 2],
            places,
        };
        net.closed = [0, 1].map(|axis| net.has_seam(axis));
        Some(net)
    }

    /// The places are the edit points of a curve, and not its CVs.
    pub(super) fn of_edit_points(mut self) -> Self {
        self.prefix = EDIT_POINT;
        self
    }

    pub(super) fn is_edit_points(&self) -> bool {
        self.prefix == EDIT_POINT
    }

    pub(super) fn size(&self) -> Cell {
        self.size
    }

    /// The key of the body that has this net.
    pub(super) fn body(&self) -> &str {
        &self.owner[0]
    }

    fn has_seam(&self, axis: usize) -> bool {
        // With three rows, the first and the last one can be the same only in a flat fold.
        let last = self.size[axis] - 1;
        let is_same = |across: usize| {
            let ends = [0, last].map(|along| self.place(oriented(axis, along, across)));
            distance(ends[0], ends[1]) <= SEAM_GAP_CM
        };
        last > 2 && (0..self.size[1 - axis]).all(is_same)
    }

    pub(super) fn place(&self, [row, column]: Cell) -> Place {
        self.places[row * self.size[1] + column]
    }

    /// The two CVs of a seam are one CV for the user, thus they have one text.
    fn seam_cell(&self, cell: Cell) -> Cell {
        [0, 1].map(|axis| {
            let is_end = self.closed[axis] && cell[axis] + 1 == self.size[axis];
            if is_end { 0 } else { cell[axis] }
        })
    }

    pub(super) fn item(&self, cell: Cell) -> String {
        let [row, column] = self.seam_cell(cell);
        let [body, part] = &self.owner;
        format!("{}{body}:{part}:{row}:{column}", self.prefix)
    }

    /// The cell of `item`; `None` for an item of another net.
    pub(super) fn cell_of(&self, item: &str) -> Option<Cell> {
        let mut words = item.strip_prefix(self.prefix)?.split(':');
        let is_own = self.owner.iter().all(|key| words.next() == Some(key));
        let mut number = || words.next()?.parse().ok();
        let cell: Cell = [number()?, number()?];
        let is_inside = (0..2).all(|axis| cell[axis] < self.size[axis]);
        (is_own && is_inside).then_some(cell)
    }

    /// Each CV one time.
    pub(super) fn cells(&self) -> BTreeSet<Cell> {
        let rows = 0..self.size[0];
        let all = rows.flat_map(|row| (0..self.size[1]).map(move |column| [row, column]));
        all.map(|cell| self.seam_cell(cell)).collect()
    }

    /// The hull lines: the two ends of each segment and the axis along which it goes.
    pub(super) fn segments(&self) -> Vec<([Cell; 2], usize)> {
        let axes = (0..2).flat_map(|axis| {
            let along = 1..self.size[axis];
            let across = self.size[1 - axis];
            along.flat_map(move |at| (0..across).map(move |side| (axis, at, side)))
        });
        axes.map(|(axis, at, side)| {
            let ends = [at - 1, at].map(|along| oriented(axis, along, side));
            (ends, axis)
        })
        .collect()
    }

    /// The four corners of each hull face, in the order of its border.
    pub(super) fn faces(&self) -> Vec<[Cell; 4]> {
        let rows = 1..self.size[0];
        let ends = rows.flat_map(|row| (1..self.size[1]).map(move |column| (row, column)));
        ends.map(|(r, c)| [[r - 1, c - 1], [r - 1, c], [r, c], [r, c - 1]])
            .collect()
    }

    /// All CVs of the hull line along `axis` that goes through `cell`.
    pub(super) fn row_through(&self, cell: Cell, axis: usize) -> Vec<Cell> {
        let along = 0..self.size[axis];
        along.map(|at| oriented(axis, at, cell[1 - axis])).collect()
    }

    /// The CV one step along `axis`. A closed direction continues over the seam, and an open one
    /// stops at its end.
    pub(super) fn step(&self, cell: Cell, axis: usize, forward: bool) -> Option<Cell> {
        // The first and the last row of a closed direction are the same CVs.
        let count = self.size[axis] - usize::from(self.closed[axis]);
        let at = cell[axis];
        let next = match (forward, self.closed[axis]) {
            (true, true) => (at + 1) % count,
            (false, true) => (at + count - 1) % count,
            (true, false) => Some(at + 1).filter(|next| *next < count)?,
            (false, false) => at.checked_sub(1)?,
        };
        let mut stepped = cell;
        stepped[axis] = next;
        Some(stepped)
    }

    fn ring(&self, cell: Cell) -> Vec<Cell> {
        let steps = |cell: Cell, axis: usize| {
            let sides = [true, false].map(|forward| self.step(cell, axis, forward));
            [Some(cell)].into_iter().chain(sides).flatten()
        };
        steps(cell, 0).flat_map(|it| steps(it, 1)).collect()
    }

    /// `picked` and the ring of CVs around it.
    pub(super) fn grown(&self, picked: &BTreeSet<Cell>) -> BTreeSet<Cell> {
        picked.iter().flat_map(|cell| self.ring(*cell)).collect()
    }

    /// The CVs of `picked` that have only picked CVs around them. A CV on an open side of the net
    /// has a free side, thus the first step takes it away.
    pub(super) fn shrunk(&self, picked: &BTreeSet<Cell>) -> BTreeSet<Cell> {
        let has_all_sides = |cell: Cell| {
            (0..2).all(|axis| {
                self.size[axis] == 1
                    || [true, false]
                        .iter()
                        .all(|way| self.step(cell, axis, *way).is_some())
            })
        };
        let is_inner = |cell: &&Cell| {
            has_all_sides(**cell) && self.ring(**cell).iter().all(|it| picked.contains(it))
        };
        picked.iter().filter(is_inner).copied().collect()
    }
}

/// A cell from its place along `axis` and across it.
fn oriented(axis: usize, along: usize, across: usize) -> Cell {
    if axis == 0 {
        [along, across]
    } else {
        [across, along]
    }
}

pub(super) fn distance(a: Place, b: Place) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// The item is a control vertex or an edit point.
pub(in crate::runtime) fn is_cv(item: &str) -> bool {
    item.starts_with(PREFIX) || item.starts_with(EDIT_POINT)
}

#[cfg(test)]
#[path = "cv_net_tests.rs"]
mod tests;
