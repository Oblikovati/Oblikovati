// SPDX-License-Identifier: GPL-2.0-only
//! Exact common volume of two placed solids.

use super::checked_shape::volume_properties;
use martensite_tkbo::brep_algo_api::BRepAlgoAPICommon;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tkmath::gp::{Axis3, Direction3, Point3, Transform3};
use martensite_tkmath::toploc::Location;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;

/// Volume (cm³) and centroid (cm) that two placed solids have in common.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidOverlap {
    pub volume: f64,
    pub centroid: [f64; 3],
}

/// Place `shape` with the row-major rigid matrix `pose`.
pub(crate) fn placed(shape: &Shape, pose: &[f64; 16]) -> Result<Shape, String> {
    let column = |c: usize| [pose[c], pose[4 + c], pose[8 + c]];
    let world = axis_system([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])?;
    let target = axis_system(column(3), column(2), column(0))?;
    let mut motion = Transform3::default();
    motion.set_displacement(world, target);
    shape
        .moved(&Location::new(motion), false)
        .map_err(|cause| format!("placement {pose:?}: expected a rigid motion: {cause}"))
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
    if bounds(a)?.is_out_box(&bounds(b)?) {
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

/// A box that contains the shape with its tolerance. Solids with separate boxes have no common
/// volume, and the boxes cost much less than a Boolean operation.
fn bounds(shape: &Shape) -> Result<BoundingBox3, String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add(shape, &mut bounds, false).map_err(|cause| format!("body bounds: {cause}"))?;
    Ok(bounds)
}
