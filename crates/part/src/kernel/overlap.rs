// SPDX-License-Identifier: GPL-2.0-only
//! Exact common volume of two placed solids.

use super::checked_shape::volume_properties;
use crate::tolerances::PLACEMENT_AXES_TOL;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICommon;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tkmath::gp::{Axis3, Direction3, Point3, Transform3};
use martensite_tkmath::toploc::Location;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};

/// Volume (cm³) and centroid (cm) that two placed solids have in common.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidOverlap {
    pub volume: f64,
    pub centroid: [f64; 3],
}

/// Place `shape` with the row-major matrix `pose`: a rotation with or without a mirror image.
pub(crate) fn placed(shape: &Shape, pose: &[f64; 16]) -> Result<Shape, String> {
    require_same_size(pose)?;
    if is_mirror(pose) {
        return mirrored(shape, pose);
    }
    let column = |c: usize| [pose[c], pose[4 + c], pose[8 + c]];
    let world = axis_system([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])?;
    let target = axis_system(column(3), column(2), column(0))?;
    let mut motion = Transform3::default();
    motion.set_displacement(world, target);
    shape
        .moved(&Location::new(motion), false)
        .map_err(|cause| format!("placement {pose:?}: expected a rigid motion: {cause}"))
}

/// The rows of a rotation are unit vectors that are square to each other.
fn require_same_size(pose: &[f64; 16]) -> Result<(), String> {
    let row = |r: usize| [pose[4 * r], pose[4 * r + 1], pose[4 * r + 2]];
    let product = |a: usize, b: usize| -> f64 { (0..3).map(|i| row(a)[i] * row(b)[i]).sum() };
    let is_exact = (0..3).all(|a| {
        (0..3).all(|b| {
            let expected = if a == b { 1.0 } else { 0.0 };
            (product(a, b) - expected).abs() <= PLACEMENT_AXES_TOL
        })
    });
    is_exact
        .then_some(())
        .ok_or_else(|| format!("placement {pose:?}: expected a rotation without a scale"))
}

fn is_mirror(m: &[f64; 16]) -> bool {
    let minor = |a: usize, b: usize| m[4 + a] * m[8 + b] - m[4 + b] * m[8 + a];
    m[0] * minor(1, 2) - m[1] * minor(0, 2) + m[2] * minor(0, 1) < 0.0
}

/// A location can hold only a motion, thus a mirror image needs a copy of the geometry.
fn mirrored(shape: &Shape, m: &[f64; 16]) -> Result<Shape, String> {
    let failure = |cause: String| format!("mirrored placement {m:?}: {cause}");
    let mut image = Transform3::default();
    image
        .set_values(std::array::from_fn(|r| {
            std::array::from_fn(|c| m[4 * r + c])
        }))
        .map_err(|cause| failure(cause.to_string()))?;
    let mut copy = BRepBuilderAPITransform::with_shape(shape, image, true, false)
        .map_err(|cause| failure(cause.to_string()))?;
    let shape = copy.shape().map_err(|cause| failure(cause.to_string()))?;
    Ok(shape.clone())
}

/// Bodies whose boxes are separate have no point in common.
pub(crate) fn have_separate_bounds(a: &Shape, b: &Shape) -> Result<bool, String> {
    Ok(bounds(a)?.is_out_box(&bounds(b)?))
}

fn axis_system(origin: [f64; 3], z: [f64; 3], x: [f64; 3]) -> Result<Axis3, String> {
    let direction = |v: [f64; 3]| {
        Direction3::new(v[0], v[1], v[2])
            .map_err(|cause| format!("placement axis {v:?}: expected a unit vector: {cause}"))
    };
    let [ox, oy, oz] = origin;
    Axis3::new(Point3::new(ox, oy, oz), direction(z)?, direction(x)?)
        .map_err(|cause| format!("placement axes {z:?} and {x:?}: {cause}"))
}

/// Intersect two solids that are already placed in one frame. Bodies that only touch give a
/// common shape without solids, thus their volume is zero and the result is `None`.
pub(crate) fn common_volume(a: &Shape, b: &Shape) -> Result<Option<SolidOverlap>, String> {
    if have_separate_bounds(a, b)? {
        return Ok(None);
    }
    let common =
        BRepAlgoAPICommon::from_shapes(a, b).map_err(|cause| format!("body overlap: {cause}"))?;
    let shape = common.shape().to_shape();
    let properties =
        volume_properties(&shape, "body overlap").map_err(|cause| cause.to_string())?;
    let volume = properties.mass();
    if volume <= crate::tolerances::MIN_OVERLAP_VOLUME_CM3 {
        return Ok(None);
    }
    let center = properties.centre_of_mass();
    Ok(Some(SolidOverlap {
        volume,
        centroid: [center.x(), center.y(), center.z()],
    }))
}

/// The diagonal (cm) of the box around `shape`.
pub(crate) fn diagonal(shape: &Shape) -> Result<f64, String> {
    let found = bounds(shape)?.get().map_err(|cause| cause.to_string())?;
    let side = |axis: usize| found[axis + 3] - found[axis];
    Ok(side(0).hypot(side(1)).hypot(side(2)))
}

/// A box that contains the shape with its tolerance. Solids with separate boxes have no common
/// volume, and the boxes cost much less than a Boolean operation.
pub(crate) fn bounds(shape: &Shape) -> Result<BoundingBox3, String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add(shape, &mut bounds, false).map_err(|cause| format!("body bounds: {cause}"))?;
    Ok(bounds)
}

/// Axis-aligned `[min, max]` corners enclosing `shapes` in O(N) via `BRepBndLib::add` (#4410).
/// Returns `None` when no shape contributes finite bounds.
pub(crate) fn shapes_bounds(shapes: &[&Shape]) -> Option<[[f64; 3]; 2]> {
    let mut box3 = BoundingBox3::default();
    let mut any = false;
    for shape in shapes {
        if BRepBndLib::add(shape, &mut box3, false).is_ok() {
            any = true;
        }
    }
    if !any {
        return None;
    }
    let limits = box3.get().ok()?;
    limits.iter().all(|v| v.is_finite()).then_some([
        [limits[0], limits[1], limits[2]],
        [limits[3], limits[4], limits[5]],
    ])
}
