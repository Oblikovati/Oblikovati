// SPDX-License-Identifier: GPL-2.0-only
//! The layout of bricks and tiles.

use super::{noise::smooth, texture::Spot, values::Values};

/// The place of a point in its tile, and the tile.
struct TilePlace {
    inside: [f64; 2],
    tile: [f64; 2],
    /// The width of the tile in tiles of the usual width.
    width: f64,
}

/// 1 in the gap between two tiles, and 0 in a tile.
pub(super) fn grout_share(values: &Values<'_>, spot: &Spot) -> f64 {
    let place = locate(values, spot.flat);
    let gap = 0.5 * values.number("grout").unwrap_or_default();
    let across = place.inside[0].min(1.0 - place.inside[0]) * place.width;
    let along = place.inside[1].min(1.0 - place.inside[1]);
    if across < gap || along < gap {
        1.0
    } else {
        0.0
    }
}

/// A factor for the color of the tile at this point.
pub(super) fn tile_tone(values: &Values<'_>, spot: &Spot) -> f64 {
    let variance = values.number("tile.variance").unwrap_or_default();
    let [column, row] = locate(values, spot.flat).tile;
    1.0 - variance * smooth([column + 0.5, 3.0 * row + 0.5, 0.5])
}

fn locate(values: &Values<'_>, [u, v]: [f64; 2]) -> TilePlace {
    let kind = values.choice("type").unwrap_or_default();
    let fine = if kind.starts_with("Fine") { 2.0 } else { 1.0 };
    let mut columns = fine * values.number("columns").unwrap_or(1.0);
    let mut rows = fine * values.number("rows").unwrap_or(1.0);
    rows *= modified(values, "column", (u * columns).floor());
    let row = (v * rows).floor();
    columns *= modified(values, "row", row);
    let across = u * columns + row_shift(values, kind, row);
    let (column, inside, width) = brick(kind, across, row);
    TilePlace {
        inside: [inside, v * rows - row],
        tile: [column, row],
        width,
    }
}

/// The factor for each n-th row or column when its section is on.
fn modified(values: &Values<'_>, section: &str, index: f64) -> f64 {
    let every = values.number(&format!("{section}.every")).unwrap_or(1.0);
    if !values.is_on(section) || index.rem_euclid(every) != 0.0 {
        return 1.0;
    }
    values.number(&format!("{section}.amount")).unwrap_or(1.0)
}

fn row_shift(values: &Values<'_>, kind: &str, row: f64) -> f64 {
    let is_odd = row.rem_euclid(2.0) == 1.0;
    match kind {
        "Stack Bond" | "Fine Stack Bond" => 0.0,
        "1/2 Running Bond" if is_odd => 0.5,
        "English Bond" if is_odd => 0.25,
        "Common Flemish Bond" if is_odd => 0.75,
        "Running Bond" | "Fine Running Bond" | "Custom" if is_odd => {
            values.number("shift").unwrap_or_default()
        }
        _ => 0.0,
    }
}

/// The index of the brick, the place in it from 0 to 1, and its width.
fn brick(kind: &str, across: f64, row: f64) -> (f64, f64, f64) {
    let is_odd = row.rem_euclid(2.0) == 1.0;
    match kind {
        "English Bond" if is_odd => {
            let half = across * 2.0;
            (half.floor(), half - half.floor(), 0.5)
        }
        "Common Flemish Bond" => flemish(across),
        _ => (across.floor(), across - across.floor(), 1.0),
    }
}

/// A full brick and then a half brick.
fn flemish(across: f64) -> (f64, f64, f64) {
    let pair = (across / 1.5).floor();
    let rest = across - 1.5 * pair;
    if rest < 1.0 {
        (2.0 * pair, rest, 1.0)
    } else {
        (2.0 * pair + 1.0, 2.0 * (rest - 1.0), 0.5)
    }
}
