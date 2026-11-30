// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking and red intersection-curve ribbon rendering for Sculpt (#3918).
use super::*;
use oblikovati_gui::{GuiSculptPick, GuiSculptPickKind};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureEvaluation},
    history::DocumentEditHistory,
    identity::DocumentGuid,
};
use oblikovati_viewport::ViewportTriangle;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_sculpt_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.sculpt.active {
            return Ok(None);
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
            oblikovati_session::selection::SelectionKind::Body,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        let feature_id = match picked.target {
            crate::part_scene::pick_candidates::PickTarget::Face(feature, _)
            | crate::part_scene::pick_candidates::PickTarget::Body(feature, _) => feature,
            _ => return Ok(None),
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let eval = self.part_scenes.current(session)?;
        let Some(body) = eval.body(feature_id) else {
            return Ok(Some(false));
        };
        let key = body
            .body_reference_key(session.history(), guid)
            .map_err(|cause| cause.to_string())?
            .to_vec();
        let name = session
            .snapshot()
            .work_geometry
            .get(feature_id)
            .map_or_else(
                |_| format!("Body{}", feature_id.0),
                |f| f.name().to_string(),
            );
        let kind = if body.is_surface() {
            GuiSculptPickKind::Surface { key, name }
        } else {
            GuiSculptPickKind::Solid { key, name }
        };
        let generation = session.generation();
        let state = &mut self.create_features.sculpt;
        state.pick_seq = state.pick_seq.saturating_add(1);
        state.pick = Some(GuiSculptPick {
            document,
            generation,
            sequence: state.pick_seq,
            kind,
        });
        Ok(Some(true))
    }
}

pub(super) fn find_body_by_key<'a>(
    eval: &'a PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    key: &[u8],
) -> Result<(FeatureId, &'a NamedSolid), String> {
    for (feature, body) in eval.ordered_body_outputs() {
        if body
            .body_reference_key(history, guid)
            .is_ok_and(|k| k == key)
        {
            return Ok((feature, body));
        }
    }
    Err(format!(
        "sculpt body key {key:?}: expected an active body in the current evaluation"
    ))
}

pub(super) fn append_curve_ribbon(
    out: &mut Vec<ViewportTriangle>,
    polyline: &[[f64; 3]],
    half_width: f32,
    color: [f32; 4],
) {
    for pair in polyline.windows(2) {
        let a = [pair[0][0] as f32, pair[0][1] as f32, pair[0][2] as f32];
        let b = [pair[1][0] as f32, pair[1][1] as f32, pair[1][2] as f32];
        let dir = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
        if len < 1.0e-6 {
            continue;
        }
        let u = [dir[0] / len, dir[1] / len, dir[2] / len];
        let up = if u[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let side = cross3(u, up);
        let side_len = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
        if side_len < 1.0e-6 {
            continue;
        }
        let s = [
            side[0] / side_len * half_width,
            side[1] / side_len * half_width,
            side[2] / side_len * half_width,
        ];
        let n = cross3(u, s);
        let n_len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1.0e-6);
        let normal = [n[0] / n_len, n[1] / n_len, n[2] / n_len];
        let neg = [-normal[0], -normal[1], -normal[2]];
        let a0 = [a[0] - s[0], a[1] - s[1], a[2] - s[2]];
        let a1 = [a[0] + s[0], a[1] + s[1], a[2] + s[2]];
        let b0 = [b[0] - s[0], b[1] - s[1], b[2] - s[2]];
        let b1 = [b[0] + s[0], b[1] + s[1], b[2] + s[2]];
        out.push(ViewportTriangle {
            positions: [a0, b0, b1],
            normals: Some([normal, normal, normal]),
            color,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [a0, b1, a1],
            normals: Some([normal, normal, normal]),
            color,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [a0, b1, b0],
            normals: Some([neg, neg, neg]),
            color,
            face_index: None,
        });
        out.push(ViewportTriangle {
            positions: [a0, a1, b1],
            normals: Some([neg, neg, neg]),
            color,
            face_index: None,
        });
    }
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
