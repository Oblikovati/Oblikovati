// SPDX-License-Identifier: GPL-2.0-only
//! The drawn shape of an interpolation spline (#4430). Close Spline and Fit Method keep the fit
//! points, and the contract does not tell the curve between them, thus the picture is the proof.

use super::super::pick;
use crate::{wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::curve_picture::{
    MOVED, PICTURE, Picture, Pixel, drawn, fit_pixels, picture,
};
use std::time::Duration;

const PICTURE_TIME: Duration = Duration::from_secs(3);

/// The marker of a point covers these places around its center. A curve covers only two of them.
const MARKER: [Pixel; 4] = [[-2, 0], [2, 0], [0, -2], [0, 2]];

/// The drawn curve is different from the noted one.
///
/// # Example
/// `curve_picture::is_reshaped(world)` after Close Spline.
pub(super) fn is_reshaped(world: &mut BddWorld) {
    let noted = noted(world);
    let changed = wait_for(PICTURE_TIME, || {
        is_different(&noted, &picture(world)).then_some(())
    });
    assert!(
        changed.is_some(),
        "spline: expected a new shape of the curve, got the old one"
    );
}

/// The drawn curve is the noted one.
///
/// # Example
/// `curve_picture::is_kept(world)` after Escape in the menu.
pub(super) fn is_kept(world: &mut BddWorld) {
    let noted = noted(world);
    let same = wait_for(PICTURE_TIME, || {
        (!is_different(&noted, &picture(world))).then_some(())
    });
    assert!(
        same.is_some(),
        "spline: expected the noted shape of the curve, got a new one"
    );
}

fn noted(world: &BddWorld) -> Picture {
    let noted = world.sketch.kv.get(PICTURE);
    let noted = noted.expect("spline: expected an earlier step that opens the menu of its curve");
    serde_json::from_str(noted).expect("picture as JSON")
}

/// The view shows the marker of each fit point.
///
/// # Example
/// `curve_picture::has_markers(world)`
pub(super) fn has_markers(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let centers = fit_pixels(world);
    let places: Vec<Pixel> = centers
        .iter()
        .flat_map(|[x, y]| MARKER.map(|[right, down]| [x + right, y + down]))
        .collect();
    let drawn = drawn(world, &places);
    let whole = drawn
        .chunks(MARKER.len())
        .all(|marker| marker.iter().all(|part| *part));
    assert!(
        whole,
        "markers at {centers:?}: expected all, drawn parts {drawn:?}"
    );
}

/// A drawn row of one picture is away from all drawn rows of the same column in the other one.
fn is_different(first: &Picture, second: &Picture) -> bool {
    let away = |rows: &[i16], others: &[i16]| {
        let near = |row: &i16| others.iter().any(|other| (row - other).abs() < MOVED);
        rows.iter().any(|row| !near(row))
    };
    let mut columns = first.iter().zip(second);
    columns.any(|(one, other)| away(one, other) || away(other, one))
}

#[cfg(test)]
mod tests {
    use super::is_different;

    #[test]
    fn a_curve_is_different_when_it_moves_in_one_column() {
        let noted = vec![vec![100, 101], vec![120]];
        assert!(!is_different(&noted, &vec![vec![101, 102], vec![121]]));
        assert!(is_different(&noted, &vec![vec![100], vec![126]]));
        assert!(is_different(&noted, &vec![vec![100, 140], vec![120]]));
    }
}
