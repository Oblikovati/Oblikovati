// SPDX-License-Identifier: GPL-2.0-only
//! A draft from a parting plane: the pull direction and the plane that does not move are different (#4425).
use super::{DraftEvalCtx, ResolvedNeutral, resolve_pull_face_by_vector};
use crate::{
    document::PartDocument,
    feature::draft::{DraftMode, DraftPartingTool, DraftRecipe},
    features::{panel_values::face_values, spec::prelude::*, wire_helpers::origin_plane_ref},
    kernel::body_queries::hex_key,
};

const PARTING_PLANE: &str = "partingPlane";

/// Use the parting plane of the request, if it has one, as the plane that does not move.
pub(super) fn with_parting_plane(
    doc: &PartDocument,
    ctx: &DraftEvalCtx<'_>,
    v: &Value,
    neutral: ResolvedNeutral,
) -> Result<ResolvedNeutral, DomainError> {
    let raw = v[PARTING_PLANE].as_str().unwrap_or_default().trim();
    if raw.is_empty() {
        return Ok(neutral);
    }
    let parting = parting_tool(doc, ctx, raw)?;
    let (pull_direction, direction_flipped) = pull_face(ctx, neutral)?;
    Ok(ResolvedNeutral {
        mode: DraftMode::PartingTool,
        pull_direction,
        parting_tool: Some(parting),
        direction_flipped,
    })
}

fn parting_tool(
    doc: &PartDocument,
    ctx: &DraftEvalCtx<'_>,
    raw: &str,
) -> Result<DraftPartingTool, DomainError> {
    if let Ok(plane) = resolve_origin_or_work_plane(doc, raw, PARTING_PLANE) {
        return Ok(match plane {
            ResolvedPlaneRef::Origin(origin) => DraftPartingTool::OriginPlane(origin),
            ResolvedPlaneRef::WorkPlane(id) => DraftPartingTool::WorkPlane(id),
        });
    }
    let refuse = |_| {
        wire_err(
            format!("{PARTING_PLANE} {raw:?}"),
            "a plane or a planar face",
        )
    };
    let face = decode_wire_ref(raw, PARTING_PLANE).map_err(refuse)?;
    ctx.face_normal(&face, PARTING_PLANE)?;
    Ok(DraftPartingTool::Face(face))
}

/// The kernel reads the pull direction from a face, thus a plane needs a parallel face of the body.
fn pull_face(
    ctx: &DraftEvalCtx<'_>,
    neutral: ResolvedNeutral,
) -> Result<(Vec<u8>, bool), DomainError> {
    let normal = match neutral.parting_tool {
        None | Some(DraftPartingTool::Face(_)) => {
            return Ok((neutral.pull_direction, neutral.direction_flipped));
        }
        Some(DraftPartingTool::OriginPlane(origin)) => origin.frame().1,
        Some(DraftPartingTool::WorkPlane(id)) => ctx.ev.datum_plane(id)?.normal(),
    };
    let side = if neutral.direction_flipped { -1.0 } else { 1.0 };
    resolve_pull_face_by_vector(ctx, normal.map(|part| side * part))
}

/// The panel values of the pull direction and of the parting plane.
pub(super) fn shown_planes(recipe: &DraftRecipe) -> [PanelValue; 2] {
    let pull = || face_values(std::slice::from_ref(&recipe.pull_direction));
    let tool = match &recipe.parting_tool {
        None => return [pull(), sel_val(Vec::new())],
        Some(DraftPartingTool::Face(face)) => format!("face:{}", hex_key(face)),
        Some(DraftPartingTool::OriginPlane(plane)) => origin_plane_ref(*plane).to_owned(),
        Some(DraftPartingTool::WorkPlane(id)) => format!("plane/{}", id.0),
    };
    let tool = sel_val(vec![tool]);
    match recipe.mode {
        DraftMode::PartingTool => [pull(), tool],
        // Without a parting plane, one plane gives the direction and does not move.
        DraftMode::FixedEdge | DraftMode::FixedPlane => [tool, sel_val(Vec::new())],
    }
}
