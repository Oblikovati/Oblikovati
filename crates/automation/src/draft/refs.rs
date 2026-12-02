// SPDX-License-Identifier: GPL-2.0-only
//! Pull-direction and parting-tool reference resolution for `features.add` `"draft"` (#4218).
use super::geom::{
    GeomFaceSelector, normalize_vector, resolve_geom_face, resolve_pull_face_by_direction,
};
use oblikovati_api::Error;
use oblikovati_model::{
    document_sketch::SketchPlacement,
    feature::{
        draft::DraftPartingTool,
        hole::HoleOriginPlane,
        work_axis::WorkAxisReference,
        work_plane::{WorkPlaneOrigin, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
    identity::DocumentGuid,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

#[derive(Debug, serde::Deserialize)]
#[serde(untagged)]
pub(super) enum PullDirectionArg {
    Ref(String),
    Vector(Vec<f64>),
    Geom(GeomFaceSelector),
}

const SUPPORTED_NEUTRAL_PLANES: &str = "origin plane (origin/plane/xy, origin/plane/xz, origin/plane/yz), work plane (plane/<index>, datum/v2/<doc-guid>/<id>: fixed-frame, offset, angle), or planar face reference";

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_parting_tool<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    files: &FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    target_body: &[u8],
    parting_face_geom: Option<&GeomFaceSelector>,
    parting_tool: Option<&str>,
    neutral_plane: Option<&str>,
) -> Result<Option<DraftPartingTool>, Error> {
    if let Some(selector) = parting_face_geom {
        let (candidate_body, face) = resolve_geom_face(
            owner,
            files,
            document,
            guid,
            selector,
            "draft partingFaceGeom",
        )?;
        if candidate_body != target_body {
            return Err(Error(
                "draft partingFaceGeom: expected a face on the same solid body as the drafted faces"
                    .into(),
            ));
        }
        return Ok(Some(DraftPartingTool::Face(face)));
    }
    let raw = parting_tool
        .filter(|s| !s.trim().is_empty())
        .or_else(|| neutral_plane.filter(|s| !s.trim().is_empty()));
    let Some(raw) = raw else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if let Some(origin) = parse_origin_plane(trimmed) {
        return Ok(Some(DraftPartingTool::OriginPlane(origin)));
    }
    if trimmed.starts_with("plane/") || trimmed.starts_with("datum/") {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot();
        return resolve_work_plane_parting(guid, snapshot, trimmed);
    }
    let face = crate::reference_bytes::hex_bytes(trimmed).map_err(|_| {
        Error(format!(
            "draft neutral plane {raw:?}: unsupported plane kind; supported kinds: {SUPPORTED_NEUTRAL_PLANES}"
        ))
    })?;
    let candidate_body = crate::hole::current_face_body(owner, files, document, guid, &face)?;
    if candidate_body != target_body {
        return Err(Error(format!(
            "draft partingTool {raw:?}: expected a face on the same solid body as the drafted faces"
        )));
    }
    Ok(Some(DraftPartingTool::Face(face)))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_pull_direction<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    target_body: &[u8],
    faces: &[Vec<u8>],
    parting_tool: Option<&DraftPartingTool>,
    pull_direction: Option<&PullDirectionArg>,
    pull_direction_geom: Option<&GeomFaceSelector>,
    pull_face_geom: Option<&GeomFaceSelector>,
) -> Result<(Vec<u8>, bool), Error> {
    let geom_sel = match (pull_direction_geom, pull_face_geom) {
        (Some(_), Some(_)) => {
            return Err(Error(
                "draft pullDirectionGeom and pullFaceGeom: specify only one geometric pull selector"
                    .into(),
            ));
        }
        (Some(sel), None) => Some(("draft pullDirectionGeom", sel)),
        (None, Some(sel)) => Some(("draft pullFaceGeom", sel)),
        (None, None) => None,
    };
    if let Some((label, sel)) = geom_sel {
        let (candidate_body, face) = resolve_geom_face(owner, files, document, guid, sel, label)?;
        if candidate_body != target_body {
            return Err(Error(format!(
                "{label}: expected a face on the same solid body as the drafted faces"
            )));
        }
        return Ok((face, false));
    }

    if let Some(pull) = pull_direction {
        return match pull {
            PullDirectionArg::Geom(sel) => {
                let (candidate_body, face) =
                    resolve_geom_face(owner, files, document, guid, sel, "draft pullDirection")?;
                if candidate_body != target_body {
                    return Err(Error(
                        "draft pullDirection: expected a face on the same solid body as the drafted faces"
                            .into(),
                    ));
                }
                Ok((face, false))
            }
            PullDirectionArg::Vector(vec) => {
                let dir = normalize_vector(vec, "draft pullDirection")?;
                resolve_pull_face_by_direction(
                    owner,
                    files,
                    document,
                    guid,
                    target_body,
                    dir,
                    None,
                    faces,
                    "draft pullDirection",
                )
            }
            PullDirectionArg::Ref(raw) => resolve_pull_ref(
                owner,
                files,
                document,
                guid,
                target_body,
                faces,
                raw,
                "draft pullDirection",
            ),
        };
    }

    match parting_tool {
        Some(DraftPartingTool::Face(face)) => Ok((face.clone(), false)),
        Some(DraftPartingTool::OriginPlane(origin)) => {
            let (plane_origin, normal) = origin.frame();
            resolve_pull_face_by_direction(
                owner,
                files,
                document,
                guid,
                target_body,
                normal,
                Some(plane_origin),
                faces,
                "draft neutralPlane",
            )
        }
        Some(DraftPartingTool::WorkPlane(id)) => {
            let datums = owner.datum_evaluation(files, document).map_err(Error)?;
            let plane = datums.plane(*id).map_err(api_error)?;
            resolve_pull_face_by_direction(
                owner,
                files,
                document,
                guid,
                target_body,
                plane.normal(),
                Some(plane.recipe().origin),
                faces,
                "draft neutralPlane",
            )
        }
        None => Err(Error(
            "draft pullDirection: expected pullDirection, pullDirectionGeom, pullFaceGeom, or neutralPlane"
                .into(),
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_pull_ref<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    target_body: &[u8],
    faces: &[Vec<u8>],
    raw: &str,
    label: &str,
) -> Result<(Vec<u8>, bool), Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(Error(format!(
            "{label}: expected a non-empty face key, plane/axis reference, or direction vector"
        )));
    }
    if let Some(origin) = parse_origin_plane(trimmed) {
        let (plane_origin, normal) = origin.frame();
        return resolve_pull_face_by_direction(
            owner,
            files,
            document,
            guid,
            target_body,
            normal,
            Some(plane_origin),
            faces,
            label,
        );
    }
    if let Some(dir) = parse_origin_axis(trimmed) {
        return resolve_pull_face_by_direction(
            owner,
            files,
            document,
            guid,
            target_body,
            dir,
            None,
            faces,
            label,
        );
    }
    if trimmed.starts_with("plane/") || trimmed.starts_with("datum/") {
        let (origin, normal) = resolve_work_plane_frame(owner, files, document, guid, trimmed)?;
        return resolve_pull_face_by_direction(
            owner,
            files,
            document,
            guid,
            target_body,
            normal,
            Some(origin),
            faces,
            label,
        );
    }
    if trimmed.starts_with("axis/") {
        let dir = resolve_work_axis_direction(owner, files, document, guid, trimmed)?;
        return resolve_pull_face_by_direction(
            owner,
            files,
            document,
            guid,
            target_body,
            dir,
            None,
            faces,
            label,
        );
    }
    let face = crate::reference_bytes::hex_bytes(trimmed)?;
    let candidate_body = crate::hole::current_face_body(owner, files, document, guid, &face)?;
    if candidate_body != target_body {
        return Err(Error(format!(
            "{label} {raw:?}: expected a face on the same solid body as the drafted faces"
        )));
    }
    Ok((face, false))
}

fn resolve_work_plane_parting(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    trimmed: &str,
) -> Result<Option<DraftPartingTool>, Error> {
    if let Some(index) = trimmed.strip_prefix("plane/") {
        let index = index.parse::<i64>().map_err(|_| {
            Error(format!(
                "draft partingTool {trimmed:?}: expected plane/<index>"
            ))
        })?;
        let (placement, _) = crate::datums::sketch_plane_at_index(snapshot, index)?;
        return match placement {
            SketchPlacement::OriginPlane(origin) => Ok(Some(DraftPartingTool::OriginPlane(
                origin_to_hole_plane(origin),
            ))),
            SketchPlacement::WorkPlane(id) => Ok(Some(DraftPartingTool::WorkPlane(id))),
            _ => Err(Error(format!(
                "draft partingTool {trimmed:?}: unsupported plane kind; supported kinds: {SUPPORTED_NEUTRAL_PLANES}"
            ))),
        };
    }
    let id =
        crate::datums::resolve_work_plane_reference(guid, snapshot, trimmed).map_err(|cause| {
            Error(format!(
                "draft neutral plane {trimmed:?}: {cause}; supported kinds: {SUPPORTED_NEUTRAL_PLANES}"
            ))
        })?;
    Ok(Some(DraftPartingTool::WorkPlane(id)))
}

fn resolve_work_plane_frame<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    trimmed: &str,
) -> Result<([f64; 3], [f64; 3]), Error> {
    let feature_or_origin = {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot();
        if let Some(index) = trimmed.strip_prefix("plane/") {
            let index = index.parse::<i64>().map_err(|_| {
                Error(format!(
                    "draft pullDirection {trimmed:?}: expected plane/<index>"
                ))
            })?;
            let (placement, _) = crate::datums::sketch_plane_at_index(snapshot, index)?;
            match placement {
                SketchPlacement::OriginPlane(origin) => {
                    return Ok(origin_to_hole_plane(origin).frame());
                }
                SketchPlacement::WorkPlane(id) => id,
                _ => {
                    return Err(Error(format!(
                        "draft pullDirection {trimmed:?}: expected an ordered work plane"
                    )));
                }
            }
        } else {
            crate::datums::resolve_work_plane_reference(guid, snapshot, trimmed)?
        }
    };
    let datums = owner.datum_evaluation(files, document).map_err(Error)?;
    let plane = datums.plane(feature_or_origin).map_err(api_error)?;
    Ok((plane.recipe().origin, plane.normal()))
}

fn resolve_work_axis_direction<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    trimmed: &str,
) -> Result<[f64; 3], Error> {
    let axis_ref = {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot();
        crate::datums::axis_reference(guid, snapshot, trimmed)?
    };
    match axis_ref {
        WorkAxisReference::OriginX => Ok([1.0, 0.0, 0.0]),
        WorkAxisReference::OriginY => Ok([0.0, 1.0, 0.0]),
        WorkAxisReference::OriginZ => Ok([0.0, 0.0, 1.0]),
        WorkAxisReference::Feature(id) => {
            let datums = owner.datum_evaluation(files, document).map_err(Error)?;
            let line = datums.axis(id).map_err(api_error)?;
            normalize_vector(&line.direction(), "draft pullDirection")
        }
    }
}

fn parse_origin_plane(raw: &str) -> Option<HoleOriginPlane> {
    match raw.to_ascii_lowercase().as_str() {
        "origin/plane/xy" | "xy" | "xy plane" => Some(HoleOriginPlane::Xy),
        "origin/plane/xz" | "xz" | "xz plane" => Some(HoleOriginPlane::Xz),
        "origin/plane/yz" | "yz" | "yz plane" => Some(HoleOriginPlane::Yz),
        _ => None,
    }
}

fn parse_origin_axis(raw: &str) -> Option<[f64; 3]> {
    match raw.to_ascii_lowercase().as_str() {
        "origin/axis/x" | "x" | "x axis" => Some([1.0, 0.0, 0.0]),
        "origin/axis/y" | "y" | "y axis" => Some([0.0, 1.0, 0.0]),
        "origin/axis/z" | "z" | "z axis" => Some([0.0, 0.0, 1.0]),
        _ => None,
    }
}

fn origin_to_hole_plane(origin: WorkPlaneOrigin) -> HoleOriginPlane {
    match origin {
        WorkPlaneOrigin::XY => HoleOriginPlane::Xy,
        WorkPlaneOrigin::XZ => HoleOriginPlane::Xz,
        WorkPlaneOrigin::YZ => HoleOriginPlane::Yz,
    }
}

fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}
