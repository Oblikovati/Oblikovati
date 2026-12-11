// SPDX-License-Identifier: GPL-2.0-only
//! Viewport geometry picking (sketch curves, work planes, faces, solids) for Split (#3918).
use super::seed;
use crate::runtime::gui_dto_bridge::ToGui;
use oblikovati_gui::{GuiSplitPick, GuiSplitPickKind, GuiSplitPickMode};
use oblikovati_model::feature::split::{SplitMode, SplitTool};

impl_desktop_owner! {
    pub(in crate::owner) fn pick_split_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.split.active {
            return Ok(None);
        }
        let generation = self.workspace_session(document)?
            .generation();
        let kind = match (
            self.create_features.split.pick_mode,
            self.create_features.split.split_mode,
        ) {
            (GuiSplitPickMode::Tool, _) => self.pick_split_tool_on_ray(document, ray, tolerance)?,
            (GuiSplitPickMode::Target, SplitMode::Faces) => {
                self.pick_split_face_on_ray(document, ray, tolerance)?
            }
            (GuiSplitPickMode::Target, SplitMode::Solid) => {
                self.pick_split_solid_on_ray(document, ray, tolerance)?
            }
        };
        let Some(kind) = kind else {
            return Ok(None);
        };
        self.create_features.split.pick_seq = self.create_features.split.pick_seq.saturating_add(1);
        self.create_features.split.pick = Some(GuiSplitPick {
            document,
            generation,
            sequence: self.create_features.split.pick_seq,
            kind,
        });
        Ok(Some(true))
    }

    fn pick_split_tool_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSplitPickKind>, String> {
        if let Some(curve) = self.pick_visible_sketch_curve(document, ray, tolerance)? {
            return Ok(Some(curve));
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::WorkPlane,
        ]);
        let mut candidates = crate::part_scene::pick_candidates::PickCandidates::new(
            crate::part_scene::pick_candidates::PickCoverage::VisiblePlanesAndNearestFaces,
        );
        self.append_visible_plane_hits(document, ray, &mut candidates)?;
        if let Ok(Some(hit)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
            && let crate::part_scene::pick_candidates::PickTarget::WorkPlane(feature) = hit.target
        {
            return Ok(Some(GuiSplitPickKind::WorkPlane(feature)));
        }
        Ok(None)
    }

    fn pick_visible_sketch_curve(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSplitPickKind>, String> {
        let Some((sketch, entity)) =
            self.pick_visible_sketch_line_entity(document, ray, tolerance, 0.12)?
        else {
            return Ok(None);
        };
        let tool = SplitTool::SketchCurve { sketch, entity };
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        let bodies: Vec<_> = evaluation.ordered_bodies().collect();
        let (default_body, default_face_count) = if bodies.len() == 1 {
            let body_key = bodies[0]
                .body_reference_key(session.history(), guid)
                .ok()
                .map(|k| k.to_vec());
            let faces = seed::pre_split_face_count(bodies[0], session.history(), guid);
            (body_key, faces)
        } else {
            (None, 0)
        };
        Ok(Some(GuiSplitPickKind::SketchCurve {
            tool: tool.to_gui(),
            default_body,
            default_face_count,
        }))
    }

    fn pick_split_face_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSplitPickKind>, String> {
        let Some(key) = self.pick_part_face_hex(document, ray, tolerance)? else { return Ok(None); };
        let (body, face) = self.resolve_split_body_and_face(document, &key)?;
        Ok(Some(GuiSplitPickKind::Face { body, face }))
    }

    fn pick_split_solid_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSplitPickKind>, String> {
        let Some(hex_key) = self.pick_part_body_hex(document, ray, tolerance)? else { return Ok(None); };
        let body = seed::decode_hex_key(&hex_key)?;
        Ok(Some(GuiSplitPickKind::Solid { body }))
    }

    fn resolve_split_body_and_face(
        &self,
        document: u64,
        face: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>), String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        for (feature, solid) in evaluation.ordered_body_outputs() {
            let Ok(keys) = solid.face_reference_keys(session.history(), guid) else {
                continue;
            };
            if keys.iter().any(|k| k.as_slice() == face) {
                let body_key = solid.body_reference_key(session.history(), guid)?.to_vec();
                let resolved_face = if self.create_features.split.editing == Some(feature) {
                    seed::remap_split_descendant_face(solid, face)
                } else {
                    face.to_vec()
                };
                return Ok((body_key, resolved_face));
            }
        }
        Err("split: expected a current solid face".into())
    }
}
