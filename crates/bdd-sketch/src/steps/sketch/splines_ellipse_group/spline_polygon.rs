// SPDX-License-Identifier: GPL-2.0-only
//! The control polygon and the curve of a planar control-vertex spline in the picture of the
//! window (#4430). The first spline of the sketch is the one in work.

use super::super::pick;
use crate::world::BddWorld;
pub(crate) use oblikovati_bdd_core::steps::sketch::splines_ellipse_group::spline_polygon::{
    curve_places, is_shown, settled_share, uncovered,
};

/// The part of a visible curve that marks and other lines do not cover.
const CURVE_SHARE: f64 = 0.9;

/// The picture shows the curve of the spline.
///
/// # Example
/// `spline_polygon::curve_is_shown(world)`
pub(super) fn curve_is_shown(world: &mut BddWorld) {
    let pixels = uncovered(world, pick::pixels_at(world, &curve_places(world)));
    let share = settled_share(world, &pixels, |share| share >= CURVE_SHARE);
    assert!(
        share >= CURVE_SHARE,
        "spline: expected its curve in the view, but {share:.2} of it is drawn"
    );
}
