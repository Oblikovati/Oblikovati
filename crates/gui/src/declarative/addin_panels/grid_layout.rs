// SPDX-License-Identifier: GPL-2.0-only
//! The places and the column widths of a grid of controls, without a window (#4411, ADR-0019).

use oblikovati_api::{
    types::{GRID_TRACK_FIXED, GRID_TRACK_FRACTION, GridTrack},
    wire::PanelControlSpec,
};
use std::collections::BTreeSet;

/// One child of the grid with its first column and row, and the number of its columns and rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PlacedCell {
    pub child: usize,
    pub column: usize,
    pub row: usize,
    pub columns: usize,
    pub rows: usize,
}

/// Put each visible child in its cell. A child without a cell goes into the next free one.
pub(super) fn place_cells(children: &[PanelControlSpec], columns: usize) -> Vec<PlacedCell> {
    let columns = columns.max(1);
    let shown = |(_, child): &(usize, &PanelControlSpec)| child.visible.as_deref() != Some(&false);
    let (fixed, free): (Vec<_>, Vec<_>) = children
        .iter()
        .enumerate()
        .filter(shown)
        .partition(|(_, child)| child.cell.is_some());
    let fixed = fixed.into_iter();
    let mut placed: Vec<_> = fixed
        .map(|(child, spec)| declared_cell(child, spec, columns))
        .collect();
    let used: BTreeSet<_> = placed.iter().flat_map(covered).collect();
    let slots = (0..).map(|slot| (slot / columns, slot % columns));
    let slots = slots.filter(|slot| !used.contains(slot));
    let free = free.into_iter().zip(slots);
    placed.extend(free.map(|((child, _), slot)| single_cell(child, slot)));
    placed.sort_by_key(|cell| (cell.row, cell.column, cell.child));
    placed
}

fn single_cell(child: usize, (row, column): (usize, usize)) -> PlacedCell {
    PlacedCell {
        child,
        column,
        row,
        columns: 1,
        rows: 1,
    }
}

fn declared_cell(child: usize, spec: &PanelControlSpec, columns: usize) -> PlacedCell {
    let cell = spec.cell.as_deref().cloned().unwrap_or_default();
    let count = |value: i64| usize::try_from(value).unwrap_or(0);
    let column = count(cell.col).min(columns - 1);
    PlacedCell {
        child,
        column,
        row: count(cell.row),
        columns: count(cell.col_span).clamp(1, columns - column),
        rows: count(cell.row_span).max(1),
    }
}

fn covered(cell: &PlacedCell) -> impl Iterator<Item = (usize, usize)> + use<> {
    let (column, columns) = (cell.column, cell.columns);
    let rows = cell.row..cell.row + cell.rows;
    rows.flat_map(move |row| (column..column + columns).map(move |column| (row, column)))
}

/// The width of each column in pixels. `texts` is the width of an automatic column.
pub(super) fn track_widths(tracks: &[GridTrack], texts: &[f32], total: f32, gap: f32) -> Vec<f32> {
    if tracks.is_empty() {
        return vec![total];
    }
    let free = total - gap * (tracks.len() - 1) as f32;
    let own = |(track, text): (&GridTrack, &f32)| match track.kind {
        GRID_TRACK_FRACTION => 0.,
        GRID_TRACK_FIXED => limited(track, track.value as f32),
        _ => limited(track, *text),
    };
    let mut widths: Vec<f32> = tracks.iter().zip(texts).map(own).collect();
    assign_fraction_widths(tracks, &mut widths, free);
    widths.iter().map(|width| width.max(1.)).collect()
}

fn assign_fraction_widths(tracks: &[GridTrack], widths: &mut [f32], free: f32) {
    let is_frac = |track: &&GridTrack| track.kind == GRID_TRACK_FRACTION;
    let parts: f64 = tracks.iter().filter(is_frac).map(|track| track.value).sum();
    let rest = (free - widths.iter().sum::<f32>()).max(0.);
    for (width, track) in widths.iter_mut().zip(tracks).filter(|(_, t)| is_frac(t)) {
        let share = if parts > 0. { track.value / parts } else { 0. };
        *width = limited(track, rest * share as f32);
    }
}

fn limited(track: &GridTrack, width: f32) -> f32 {
    let most = if track.max_px > 0. {
        track.max_px as f32
    } else {
        f32::MAX
    };
    width.min(most).max(track.min_px as f32)
}
