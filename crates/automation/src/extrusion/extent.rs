// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{
    document_sketch::SketchPlacement,
    feature::{
        sketch_prism::{SketchPrismExtent, ThroughAllDirection},
        work_plane::{WorkPlaneFaceReference, WorkPlaneOrigin, WorkPlaneReference},
    },
};

pub(super) fn reference_extent(
    snapshot: &DocumentSnapshot,
    input: &Extrude,
    geom: &super::face_geom::ResolvedGeomFaces,
) -> Result<Option<SketchPrismExtent>, Error> {
    let has_from = !input.from_face.trim().is_empty() || input.from_face_geom.is_some();
    let has_to = !input.to_face.trim().is_empty() || input.to_face_geom.is_some();
    match input.extent.trim().to_ascii_lowercase().as_str() {
        "" | "distance" if !has_from && !has_to => Ok(None),
        "" | "distance" => Err(Error(
            "extrude distance extent: expected no fromFace, toFace, fromFaceGeom, or toFaceGeom"
                .into(),
        )),
        "through-all" => through_all(input, has_from, has_to).map(Some),
        "distance-from-face" => {
            distance_from_face(snapshot, input, geom, has_from, has_to).map(Some)
        }
        "to-face" | "to" | "from-to" => {
            parse_plane_extent(snapshot, input, geom, has_from).map(Some)
        }
        _ => Err(Error(format!(
            "extrude extent {:?}: expected distance, through-all, to-face, from-to, or distance-from-face",
            input.extent
        ))),
    }
}

fn through_all(input: &Extrude, has_from: bool, has_to: bool) -> Result<SketchPrismExtent, Error> {
    if !input.operation.trim().eq_ignore_ascii_case("cut") {
        return Err(Error("extrude Through All: expected operation Cut".into()));
    }
    if has_to || has_from || !input.second_distance.is_empty() {
        return Err(Error(
            "extrude Through All: expected direction without face bounds or Distance B".into(),
        ));
    }
    let direction = match input.direction.trim().to_ascii_lowercase().as_str() {
        "negative" => ThroughAllDirection::Negative,
        "symmetric" => ThroughAllDirection::Symmetric,
        _ => ThroughAllDirection::Positive,
    };
    Ok(SketchPrismExtent::ThroughAll { direction })
}

fn distance_from_face(
    snapshot: &DocumentSnapshot,
    input: &Extrude,
    geom: &super::face_geom::ResolvedGeomFaces,
    has_from: bool,
    has_to: bool,
) -> Result<SketchPrismExtent, Error> {
    if has_from && has_to {
        return Err(Error(
            "extrude distance-from-face: expected a single start reference in fromFace/fromFaceGeom or toFace/toFaceGeom".into(),
        ));
    }
    let from = if has_from {
        resolve_plane_target(
            snapshot,
            "fromFace",
            &input.from_face,
            input.from_face_geom.is_some(),
            geom.from.as_ref(),
        )?
    } else {
        resolve_plane_target(
            snapshot,
            "toFace",
            &input.to_face,
            input.to_face_geom.is_some(),
            geom.to.as_ref(),
        )?
    };
    Ok(SketchPrismExtent::DistanceFromPlane { from })
}

fn parse_plane_extent(
    snapshot: &DocumentSnapshot,
    input: &Extrude,
    geom: &super::face_geom::ResolvedGeomFaces,
    has_from: bool,
) -> Result<SketchPrismExtent, Error> {
    if !input.second_distance.is_empty() {
        return Err(Error("extrude plane extent: expected no Distance B".into()));
    }
    let to = resolve_plane_target(
        snapshot,
        "toFace",
        &input.to_face,
        input.to_face_geom.is_some(),
        geom.to.as_ref(),
    )?;
    if input.extent.trim().eq_ignore_ascii_case("from-to") {
        let from = resolve_plane_target(
            snapshot,
            "fromFace",
            &input.from_face,
            input.from_face_geom.is_some(),
            geom.from.as_ref(),
        )?;
        return Ok(SketchPrismExtent::FromTo { from, to });
    }
    if has_from {
        return Err(Error(
            "extrude to-face: expected no fromFace or fromFaceGeom".into(),
        ));
    }
    Ok(SketchPrismExtent::ToFace { to })
}

fn resolve_plane_target(
    snapshot: &DocumentSnapshot,
    field: &str,
    value: &str,
    has_geom: bool,
    resolved_geom: Option<&WorkPlaneReference>,
) -> Result<WorkPlaneReference, Error> {
    if has_geom {
        return resolved_geom.cloned().ok_or_else(|| {
            Error(format!(
                "extrude {field}Geom: expected an active part replay owner"
            ))
        });
    }
    plane_reference(snapshot, field, value)
}

fn plane_reference(
    snapshot: &DocumentSnapshot,
    field: &str,
    value: &str,
) -> Result<WorkPlaneReference, Error> {
    let value = value.trim();
    let error = |reason| Error(format!("extrude {field} {value:?}: {reason}"));
    let reference = match value {
        "origin/plane/xy" => WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        "origin/plane/xz" => WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
        "origin/plane/yz" => WorkPlaneReference::Origin(WorkPlaneOrigin::YZ),
        "" => {
            return Err(error(
                "expected a planar face key, plane index, or origin plane".into(),
            ));
        }
        _ => parse_named_plane(snapshot, value).map_err(|cause| error(cause.to_string()))?,
    };
    Ok(reference)
}

fn parse_named_plane(
    snapshot: &DocumentSnapshot,
    value: &str,
) -> Result<WorkPlaneReference, Error> {
    if let Some(index) = value.strip_prefix("plane/") {
        let index = index
            .parse::<i64>()
            .map_err(|_| Error("expected plane/<index>".into()))?;
        let (placement, _) = crate::datums::sketch_plane_at_index(snapshot, index)?;
        return match placement {
            SketchPlacement::OriginPlane(origin) => Ok(WorkPlaneReference::Origin(origin)),
            SketchPlacement::WorkPlane(id) => Ok(WorkPlaneReference::Feature(id)),
            _ => Err(Error("expected an ordered work plane".into())),
        };
    }
    if value.starts_with("datum/v1/") {
        return crate::datums::resolve_work_plane_reference(snapshot, value)
            .map(WorkPlaneReference::Feature);
    }
    let bytes = crate::reference_bytes::hex_bytes(value)?;
    WorkPlaneFaceReference::new(bytes)
        .map(WorkPlaneReference::Face)
        .map_err(Error)
}
