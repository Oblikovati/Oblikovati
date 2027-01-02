// SPDX-License-Identifier: GPL-2.0-only
//! Division of closed surfaces and closed edges before the sewing of a stitch (#4405).
use crate::feature::stitch::StitchOptions;
use martensite_tkbrep::topods::Shape;
use martensite_tkshhealing::shape_upgrade::{
    ShapeDivider, ShapeUpgradeShapeDivideClosed, ShapeUpgradeShapeDivideClosedEdges,
};

/// The surfaces with the divisions that the options ask for.
///
/// Example: `let halves = detached(vec![cylinder], options)?;`
pub(super) fn detached(surfaces: Vec<Shape>, options: StitchOptions) -> Result<Vec<Shape>, String> {
    let surfaces = surfaces.into_iter();
    surfaces.map(|it| detached_surface(it, options)).collect()
}

/// The surface with the divisions that the options ask for. A closed surface becomes two patches for
/// each closed direction, with an edge at the seam. A closed edge becomes two edges.
fn detached_surface(surface: Shape, options: StitchOptions) -> Result<Shape, String> {
    let mut shape = surface;
    if options.detach_periodic {
        let divider = ShapeUpgradeShapeDivideClosed::new(shape.clone());
        shape = divided(&divider, shape, "detach periodic surfaces")?;
    }
    if options.detach_single_curve_edges {
        let divider = ShapeUpgradeShapeDivideClosedEdges::new(shape.clone());
        shape = divided(&divider, shape, "detach single curve edges")?;
    }
    Ok(shape)
}

/// The result of `divider`, or the `source` when it has nothing to divide.
fn divided(divider: &impl ShapeDivider, source: Shape, label: &str) -> Result<Shape, String> {
    let is_changed = ShapeDivider::perform(divider, true);
    let is_changed = is_changed.map_err(|cause| format!("stitch, {label}: {cause}"))?;
    Ok(match is_changed {
        true => divider.shape_divide_base().result(),
        false => source,
    })
}

#[cfg(test)]
#[path = "stitch_detach_tests.rs"]
mod tests;
