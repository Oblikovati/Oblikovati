// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch Line validation, coincident notice, and inferred coincident constraints (#4431).

use super::{
    DesktopRuntime, sketch3d_panels_commit::encode_wire_cmd, sketch3d_panels_helpers::Sketch3DPicks,
};
use oblikovati_api::wire::{
    AddSketch3DConstraintArgs, AddSketch3DEntityResult, METHOD_SKETCH3_D_ADD_CONSTRAINT,
};
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

const VEC3_NORM_TOL: f64 = 1e-12;

pub(super) fn validate_basic_entity_points(
    kind: Sketch3DPanelKind,
    pts: Vec<[f64; 3]>,
) -> Result<Vec<[f64; 3]>, String> {
    if kind == Sketch3DPanelKind::Line && pts.len() >= 2 {
        let [dx, dy, dz] = [
            pts[1][0] - pts[0][0],
            pts[1][1] - pts[0][1],
            pts[1][2] - pts[0][2],
        ];
        if dx * dx + dy * dy + dz * dz <= VEC3_NORM_TOL {
            return Err("Failed to create a 3D line because the end points were coincident".into());
        }
    }
    Ok(pts)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn maybe_infer_line_coincident(
        &mut self,
        kind: Sketch3DPanelKind,
        picks: &Sketch3DPicks<'_>,
        replies: &[Vec<u8>],
    ) {
        if !infers_coincident(kind) || !self.spatial_infer_constraints() {
            return;
        }
        let pairs = inferred_coincident_pairs(picks, replies);
        if pairs.is_empty() {
            return;
        }
        let _ = self
            .workspace
            .commit_sketch3d_batch("Infer 3D Coincident", false, |sid| {
                encode_coincident_batch(sid, &pairs)
            });
    }

    pub(super) fn active_doc_display_name(&self) -> &str {
        self.workspace
            .active_document()
            .map(|doc| doc.display_name().trim())
            .filter(|name| !name.is_empty())
            .unwrap_or("Part")
    }

    pub(super) fn try_show_coincident_line_notice(
        &mut self,
        kind: Sketch3DPanelKind,
        err: &str,
    ) -> bool {
        if kind != Sketch3DPanelKind::Line || !err.contains("coincident") {
            return false;
        }
        self.cancel_sketch3d_panel();
        self.frame.sheet_notice = Some(oblikovati_gui::GuiSheetNotice {
            title: "Create Line",
            text: "Failed to create a 3D line because the end points were coincident".into(),
            answer: "Cancel",
        });
        self.status_message = err.to_owned();
        true
    }
}

fn infers_coincident(kind: Sketch3DPanelKind) -> bool {
    matches!(
        kind,
        Sketch3DPanelKind::Line | Sketch3DPanelKind::Spline | Sketch3DPanelKind::ControlPointSpline
    )
}

fn inferred_coincident_pairs(
    picks: &Sketch3DPicks<'_>,
    replies: &[Vec<u8>],
) -> Vec<(u64, u64, String)> {
    let Some(added) = replies
        .first()
        .and_then(|raw| serde_json::from_slice::<AddSketch3DEntityResult>(raw).ok())
    else {
        return Vec::new();
    };
    let endpoints = added.point_i_ds.unwrap_or_default();
    picks
        .for_selector("points")
        .iter()
        .zip(endpoints.iter())
        .filter_map(|((_, item), &pt_id)| parse_coincident_pick(item, pt_id))
        .collect()
}

fn parse_coincident_pick(item: &str, pt_id: u64) -> Option<(u64, u64, String)> {
    if let Some(rest) = item.strip_prefix("planar_point:") {
        let (sid, pid) = rest.split_once(':')?;
        let target_id = pid.parse::<u64>().ok()?;
        let _ = sid.parse::<u64>().ok()?;
        return Some((pt_id, target_id, format!("planar_sketch:{sid}")));
    }
    let curve_id = item.strip_prefix("entity:")?.parse::<u64>().ok()?;
    Some((pt_id, curve_id, String::new()))
}

fn encode_coincident_batch(
    sid: i64,
    pairs: &[(u64, u64, String)],
) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError> {
    pairs
        .iter()
        .map(|(pt_id, target_id, face_ref)| {
            let args = AddSketch3DConstraintArgs {
                sketch_index: sid,
                kind: "coincident".into(),
                entities: Some(vec![*pt_id, *target_id]),
                face_ref: face_ref.clone(),
            };
            encode_wire_cmd(METHOD_SKETCH3_D_ADD_CONSTRAINT, &args).map_err(WorkspaceError::Invalid)
        })
        .collect()
}
