// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{
    document_sketch::SketchPlacement,
    feature::{
        sketch_prism::{ExtrudeEndCondition, SketchPrismExtent, ThroughAllDirection},
        work_plane::{WorkPlaneFaceReference, WorkPlaneOrigin, WorkPlaneReference},
    },
    identity::DocumentGuid,
};

pub(super) struct ParsedExtent {
    pub(super) extent: Option<SketchPrismExtent>,
    pub(super) owned_first_scalar: Option<String>,
    pub(super) owned_second_scalar: Option<String>,
    pub(super) force_symmetric: bool,
}

impl ParsedExtent {
    fn legacy(extent: Option<SketchPrismExtent>) -> Self {
        Self {
            extent,
            owned_first_scalar: None,
            owned_second_scalar: None,
            force_symmetric: false,
        }
    }
}

pub(super) fn reference_extent(
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    geom: &super::face_geom::ResolvedGeomTargets,
) -> Result<ParsedExtent, Error> {
    let has_from = !input.from_face.trim().is_empty() || input.from_face_geom.is_some();
    let has_to = !input.to_face.trim().is_empty() || input.to_face_geom.is_some();
    let ext1 = input.extent.trim().to_ascii_lowercase();
    let has_dir2 = input.has_second_direction();

    if ext1 == "mid-plane" {
        if has_from || has_to || has_dir2 || !input.second_distance.trim().is_empty() {
            return Err(Error(
                "extrude mid-plane: expected distance without face bounds or Direction 2".into(),
            ));
        }
        return Ok(ParsedExtent {
            extent: None,
            owned_first_scalar: None,
            owned_second_scalar: None,
            force_symmetric: true,
        });
    }

    if ext1 == "through-all-both" {
        if has_from || has_to || has_dir2 || !input.second_distance.trim().is_empty() {
            return Err(Error(
                "extrude through-all-both: expected no face bounds or Direction 2".into(),
            ));
        }
        return Ok(ParsedExtent::legacy(Some(SketchPrismExtent::ThroughAll {
            direction: ThroughAllDirection::Symmetric,
        })));
    }

    let wants_directional = has_dir2
        || matches!(
            ext1.as_str(),
            "up-to-next"
                | "to-next"
                | "up-to-surface"
                | "to-surface"
                | "offset-from-surface"
                | "up-to-vertex"
                | "to-vertex"
                | "up-to-body"
                | "to-body"
        )
        || (matches!(ext1.as_str(), "to-face" | "to")
            && (input.direction.trim().eq_ignore_ascii_case("negative")
                || !input.taper.trim().is_empty()));

    if wants_directional {
        return parse_directional(guid, snapshot, input, geom, &ext1, has_dir2);
    }

    match ext1.as_str() {
        "" | "distance" | "blind" if !has_from && !has_to => Ok(ParsedExtent::legacy(None)),
        "" | "distance" | "blind" => Err(Error(
            "extrude distance extent: expected no fromFace, toFace, fromFaceGeom, or toFaceGeom"
                .into(),
        )),
        "through-all" => {
            through_all(input, has_from, has_to).map(|e| ParsedExtent::legacy(Some(e)))
        }
        "distance-from-face" => distance_from_face(guid, snapshot, input, geom, has_from, has_to)
            .map(|e| ParsedExtent::legacy(Some(e))),
        "to-face" | "to" | "from-to" => parse_plane_extent(guid, snapshot, input, geom, has_from)
            .map(|e| ParsedExtent::legacy(Some(e))),
        _ => Err(Error(format!(
            "extrude extent {:?}: expected distance, blind, through-all, through-all-both, to-next, up-to-next, to-face, up-to-surface, offset-from-surface, up-to-vertex, up-to-body, mid-plane, from-to, or distance-from-face",
            input.extent
        ))),
    }
}

fn parse_directional(
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    geom: &super::face_geom::ResolvedGeomTargets,
    ext1: &str,
    has_dir2: bool,
) -> Result<ParsedExtent, Error> {
    if input.direction.trim().eq_ignore_ascii_case("symmetric") {
        return Err(Error(
            "directional extrude: expected positive or negative direction, not symmetric".into(),
        ));
    }
    let (first, owned_first_scalar) = parse_direction_one(guid, snapshot, input, geom, ext1)?;
    let (second, owned_second_scalar) = if has_dir2 {
        let (cond, owned) = parse_direction_two(guid, snapshot, input, geom)?;
        (Some(cond), owned)
    } else {
        (None, None)
    };
    Ok(ParsedExtent {
        extent: Some(SketchPrismExtent::Directional { first, second }),
        owned_first_scalar,
        owned_second_scalar,
        force_symmetric: false,
    })
}

fn parse_direction_one(
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    geom: &super::face_geom::ResolvedGeomTargets,
    ext1: &str,
) -> Result<(ExtrudeEndCondition, Option<String>), Error> {
    match ext1 {
        "" | "distance" | "blind" => {
            let d = distance(snapshot, &input.distance)?;
            let owned = matches!(d, DatumLength::Constant(_)).then(|| input.distance.trim().into());
            Ok((ExtrudeEndCondition::Blind { distance: d }, owned))
        }
        "through-all" => Ok((ExtrudeEndCondition::ThroughAll, None)),
        "to-next" | "up-to-next" => Ok((ExtrudeEndCondition::UpToNext, None)),
        "to-face" | "to" | "up-to-surface" | "to-surface" => {
            let target = resolve_plane_target(
                guid,
                snapshot,
                "toFace",
                &input.to_face,
                input.to_face_geom.is_some(),
                geom.to.as_ref(),
            )?;
            Ok((ExtrudeEndCondition::UpToSurface { target }, None))
        }
        "offset-from-surface" => {
            let target = resolve_plane_target(
                guid,
                snapshot,
                "toFace",
                &input.to_face,
                input.to_face_geom.is_some(),
                geom.to.as_ref(),
            )?;
            let expr = input.effective_offset1();
            let offset = extrusion_length(snapshot, expr, "extrude surface offset")?;
            let owned = matches!(offset, DatumLength::Constant(_)).then(|| expr.trim().into());
            Ok((
                ExtrudeEndCondition::OffsetFromSurface {
                    target,
                    offset,
                    reverse_offset: input.reverse_offset,
                },
                owned,
            ))
        }
        "up-to-vertex" | "to-vertex" => {
            let point = geom.vertex1.ok_or_else(|| {
                Error("extrude up-to-vertex: expected toVertex or toVertexGeom [x, y, z]".into())
            })?;
            Ok((ExtrudeEndCondition::UpToVertex { point }, None))
        }
        "up-to-body" | "to-body" => Ok((
            ExtrudeEndCondition::UpToBody {
                body_key: geom.body1.clone(),
            },
            None,
        )),
        _ => Err(Error(format!(
            "extrude extent {:?}: unsupported directional end condition",
            input.extent
        ))),
    }
}

fn parse_direction_two(
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    geom: &super::face_geom::ResolvedGeomTargets,
) -> Result<(ExtrudeEndCondition, Option<String>), Error> {
    let ext2 = input.extent2.trim().to_ascii_lowercase();
    match ext2.as_str() {
        "" | "distance" | "blind" => {
            let expr = input.effective_distance2();
            let d = extrusion_length(snapshot, expr, "extrude Distance B")?;
            let owned = matches!(d, DatumLength::Constant(_)).then(|| expr.trim().into());
            Ok((ExtrudeEndCondition::Blind { distance: d }, owned))
        }
        "through-all" => Ok((ExtrudeEndCondition::ThroughAll, None)),
        "to-next" | "up-to-next" => Ok((ExtrudeEndCondition::UpToNext, None)),
        "to-face" | "to" | "up-to-surface" | "to-surface" => {
            let target = resolve_plane_target(
                guid,
                snapshot,
                "toFace2",
                &input.to_face2,
                input.to_face_geom2.is_some(),
                geom.to2.as_ref(),
            )?;
            Ok((ExtrudeEndCondition::UpToSurface { target }, None))
        }
        "offset-from-surface" => {
            let target = resolve_plane_target(
                guid,
                snapshot,
                "toFace2",
                &input.to_face2,
                input.to_face_geom2.is_some(),
                geom.to2.as_ref(),
            )?;
            let expr = input.effective_offset2();
            let offset = extrusion_length(snapshot, expr, "extrude Direction 2 surface offset")?;
            let owned = matches!(offset, DatumLength::Constant(_)).then(|| expr.trim().into());
            Ok((
                ExtrudeEndCondition::OffsetFromSurface {
                    target,
                    offset,
                    reverse_offset: input.reverse_offset2,
                },
                owned,
            ))
        }
        "up-to-vertex" | "to-vertex" => {
            let point = geom.vertex2.ok_or_else(|| {
                Error(
                    "extrude Direction 2 up-to-vertex: expected toVertex2 or toVertexGeom2 [x, y, z]"
                        .into(),
                )
            })?;
            Ok((ExtrudeEndCondition::UpToVertex { point }, None))
        }
        "up-to-body" | "to-body" => Ok((
            ExtrudeEndCondition::UpToBody {
                body_key: geom.body2.clone(),
            },
            None,
        )),
        _ => Err(Error(format!(
            "extrude extent2 {:?}: expected blind, distance, through-all, up-to-next, up-to-surface, offset-from-surface, up-to-vertex, or up-to-body",
            input.extent2
        ))),
    }
}

fn through_all(
    input: &ExtrudeArgs,
    has_from: bool,
    has_to: bool,
) -> Result<SketchPrismExtent, Error> {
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
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    geom: &super::face_geom::ResolvedGeomTargets,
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
            guid,
            snapshot,
            "fromFace",
            &input.from_face,
            input.from_face_geom.is_some(),
            geom.from.as_ref(),
        )?
    } else {
        resolve_plane_target(
            guid,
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
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    geom: &super::face_geom::ResolvedGeomTargets,
    has_from: bool,
) -> Result<SketchPrismExtent, Error> {
    if !input.second_distance.is_empty() {
        return Err(Error("extrude plane extent: expected no Distance B".into()));
    }
    let to = resolve_plane_target(
        guid,
        snapshot,
        "toFace",
        &input.to_face,
        input.to_face_geom.is_some(),
        geom.to.as_ref(),
    )?;
    if input.extent.trim().eq_ignore_ascii_case("from-to") {
        let from = resolve_plane_target(
            guid,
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
    guid: Option<DocumentGuid>,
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
    plane_reference(guid, snapshot, field, value)
}

fn plane_reference(
    guid: Option<DocumentGuid>,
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
        _ => parse_named_plane(guid, snapshot, value).map_err(|cause| error(cause.to_string()))?,
    };
    Ok(reference)
}

fn parse_named_plane(
    guid: Option<DocumentGuid>,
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
    if value.starts_with("datum/") {
        let guid = guid.ok_or_else(|| {
            Error(format!(
                "datum reference {value:?}: expected an owning document identity"
            ))
        })?;
        return crate::datums::resolve_work_plane_reference(guid, snapshot, value)
            .map(WorkPlaneReference::Feature);
    }
    let bytes = crate::reference_bytes::hex_bytes(value)?;
    WorkPlaneFaceReference::new(bytes)
        .map(WorkPlaneReference::Face)
        .map_err(Error)
}
