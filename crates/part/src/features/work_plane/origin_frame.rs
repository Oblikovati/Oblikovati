// SPDX-License-Identifier: GPL-2.0-only
//! The origin planes, axes, and center point in the work feature lists (#4308).
//!
//! The lists give the origin frame first, then the user work features. An index is the position in
//! the list; `wire_index` refuses the position of an origin item for a change.

use crate::{
    document::PartDocument,
    origin_visibility::{OriginItem, OriginVisibility},
};
use oblikovati_api::{
    types::{
        WORK_AXIS_LINE, WORK_PLANE_FIXED, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_X_AXIS,
        WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS, WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::{RedefineWorkPlaneArgs, WorkAxisInfo, WorkPlaneInfo, WorkPointInfo},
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
    .zip(0..)
    .map(|((item, reference, plane), place)| WorkPlaneInfo {
        index: place,
        visible: doc.origin_visibility().is_visible(item),
        auto_resize: !doc.origin_fixed_sizes().contains(&item),
        ..plane_info(item, reference, &plane)
    })
    .collect()
}

const PLANES: [OriginItem; 3] = [
    OriginItem::YzPlane,
    OriginItem::XzPlane,
    OriginItem::XyPlane,
];

/// Change the only setting of an origin plane that a user can change: Auto-Resize. Gives nothing
/// for a plane of the user and for a request with a different change.
pub(super) fn resized(
    doc: &mut PartDocument,
    req: &RedefineWorkPlaneArgs,
) -> Option<WorkPlaneInfo> {
    let place = usize::try_from(req.index).ok()?;
    let item = *PLANES.get(place)?;
    let automatic = **req.auto_resize.as_ref()?;
    let only_resize = RedefineWorkPlaneArgs {
        index: req.index,
        auto_resize: req.auto_resize.clone(),
        ..Default::default()
    };
    if *req != only_resize {
        return None;
    }
    doc.set_origin_auto_resize(item, automatic);
    planes(doc).into_iter().nth(place)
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
    .enumerate()
    .map(|(i, (item, reference, dir))| origin_axis_info(i as i64, item, reference, dir))
    .collect()
}

fn origin_axis_info(
    index: i64,
    item: OriginItem,
    reference: &str,
    direction: [f64; 3],
) -> WorkAxisInfo {
    WorkAxisInfo {
        index,
        name: item.label().into(),
        ref_: reference.into(),
        kind: WORK_AXIS_LINE.0.into_owned(),
        origin: Some(vec![0.0; 3]),
        direction: Some(direction.to_vec()),
        is_origin: true,
        healthy: true,
        ..WorkAxisInfo::default()
    }
}

/// The center point of the origin frame.
pub(in crate::features) fn center_point(visibility: &OriginVisibility) -> WorkPointInfo {
    let item = OriginItem::CenterPoint;
    WorkPointInfo {
        index: 0,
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
