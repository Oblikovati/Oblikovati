// SPDX-License-Identifier: GPL-2.0-only
//! How far an offset surface is from the exact offset (#4405).
use super::super::achieved::{current_operation, largest_gap, places};
use crate::{
    document::PartDocument,
    feature::{FeatureId, surfacing_feature::SurfacingOperation},
    surfacing::{advanced_ops::OffsetRecipe, primary_surfaces::NurbsSurfacePatch},
};

/// The largest distance in cm between the offset with this number and the exact offset of its
/// source. Only the automatic mode has a limit for it, thus the user must see it for the others.
/// For a trimmed offset it is the distance of the complete surface.
///
/// Example: `let distance = achieved_deviation(doc, feature.id());`
pub(in super::super) fn achieved_deviation(doc: &PartDocument, id: FeatureId) -> Option<f64> {
    let is_offset =
        |it: &SurfacingOperation| matches!(it, SurfacingOperation::SurfaceOffset { .. });
    let SurfacingOperation::SurfaceOffset {
        base_surface: source,
        distance,
        recipe,
        ..
    } = current_operation(doc, None, (id, is_offset))?
    else {
        return None;
    };
    // The distances of the corners have only the automatic mode, and no row for its result.
    if recipe.corners.is_some() {
        return None;
    }
    largest_deviation(&source, distance, &recipe)
}

fn largest_deviation(
    source: &NurbsSurfacePatch,
    distance: f64,
    recipe: &OffsetRecipe,
) -> Option<f64> {
    let result = recipe.offset(source, distance).ok()?;
    let ((u0, u1), (v0, v1)) = (source.u_domain(), source.v_domain());
    let wanted = |(s, t): (f64, f64)| {
        let uv = [u0 + s * (u1 - u0), v0 + t * (v1 - v0)];
        let point = recipe.exact_point(source, distance, uv).ok();
        point.map(|point| ((s, t), point))
    };
    let points: Option<Vec<_>> = places(source, &result).into_iter().map(wanted).collect();
    Some(largest_gap(points?.into_iter(), &result))
}
