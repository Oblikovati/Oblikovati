// SPDX-License-Identifier: GPL-2.0-only
//! The origin planes, axes, and center point in the work feature lists (#4308).
//!
//! The lists give the origin frame first, then the user work features. An index of a user work
//! feature is its feature ID. The origin items get negative indexes, which are never feature IDs,
//! so a call that redefines or flips an origin plane is refused.

use crate::{
    document::PartDocument,
    origin_visibility::{OriginItem, OriginVisibility},
};
use oblikovati_api::{
    types::{
        WORK_AXIS_LINE, WORK_PLANE_FIXED, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_X_AXIS,
        WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS, WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::{WorkAxisInfo, WorkPlaneInfo, WorkPointInfo},
};
use oblikovati_sketch::SketchPlane;

/// The three origin planes, in the order of the Model Browser.
pub(in crate::features) fn planes(doc: &PartDocument) -> Vec<WorkPlaneInfo> {
    [
        (OriginItem::YzPlane, WORK_REF_YZ_PLANE, SketchPlane::yz()),
        (OriginItem::XzPlane, WORK_REF_XZ_PLANE, SketchPlane::xz()),
        (OriginItem::XyPlane, WORK_REF_XY_PLANE, SketchPlane::xy()),
    ]
    .into_iter()
    .zip(1..)
    .map(|((item, reference, plane), place)| WorkPlaneInfo {
        index: -place,
        visible: doc.origin_visibility().is_visible(item),
        ..plane_info(item, reference, &plane)
    })
    .collect()
}

fn plane_info(item: OriginItem, reference: &str, plane: &SketchPlane) -> WorkPlaneInfo {
    let recipe = plane.recipe();
    WorkPlaneInfo {
        name: item.label().into(),
        ref_: reference.into(),
        origin: Some(recipe.origin.to_vec()),
        normal: Some(crate::vec3::cross(recipe.x_axis, recipe.y_axis).to_vec()),
        is_origin: true,
        healthy: true,
        kind: WORK_PLANE_FIXED.0.into_owned(),
        ..WorkPlaneInfo::default()
    }
}

/// The three origin axes. The API has no visibility in an axis row.
pub(in crate::features) fn axes() -> Vec<WorkAxisInfo> {
    [
        (OriginItem::XAxis, WORK_REF_X_AXIS, [1.0, 0.0, 0.0]),
        (OriginItem::YAxis, WORK_REF_Y_AXIS, [0.0, 1.0, 0.0]),
        (OriginItem::ZAxis, WORK_REF_Z_AXIS, [0.0, 0.0, 1.0]),
    ]
    .into_iter()
    .zip(1..)
    .map(|((item, reference, direction), place)| WorkAxisInfo {
        index: -place,
        name: item.label().into(),
        ref_: reference.into(),
        kind: WORK_AXIS_LINE.0.into_owned(),
        origin: Some(vec![0.0; 3]),
        direction: Some(direction.to_vec()),
        is_origin: true,
        healthy: true,
        ..WorkAxisInfo::default()
    })
    .collect()
}

/// The center point of the origin frame.
pub(in crate::features) fn center_point(visibility: &OriginVisibility) -> WorkPointInfo {
    let item = OriginItem::CenterPoint;
    WorkPointInfo {
        index: -1,
        name: item.label().into(),
        ref_: WORK_REF_CENTER.into(),
        position: Some(vec![0.0; 3]),
        is_origin: true,
        visible: visibility.is_visible(item),
        healthy: true,
        kind: WORK_POINT_POSITION.0.into_owned(),
        ..WorkPointInfo::default()
    }
}

#[cfg(test)]
#[path = "origin_frame_tests.rs"]
mod tests;
