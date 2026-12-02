// SPDX-License-Identifier: GPL-2.0-only
//! Viewport geometry picking (sketch bend lines and solids) for Part Modify Bend Part (#3918).
use super::seed;
use oblikovati_gui::{GuiBendPartPick, GuiBendPartPickKind, GuiBendPartPickMode};

impl_desktop_owner! {
    pub(in crate::owner) fn pick_bend_part_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.bend_part.active {
            return Ok(None);
        }
        let generation = self.workspace_session(document)?
            .generation();
        let kind = match self.create_features.bend_part.pick_mode {
            GuiBendPartPickMode::BendLine => {
                self.pick_bend_part_sketch_line(document, ray, tolerance)?
            }
            GuiBendPartPickMode::Solid => self.pick_bend_part_solid(document, ray, tolerance)?,
        };
        let Some(kind) = kind else {
            // Swallow viewport clicks while Bend Part is active so clicking model edges
            // does not populate Bend Line or trigger ambient selection.
            return Ok(Some(false));
        };
        self.create_features.bend_part.pick_seq =
            self.create_features.bend_part.pick_seq.saturating_add(1);
        self.create_features.bend_part.pick = Some(GuiBendPartPick {
            document,
            generation,
            sequence: self.create_features.bend_part.pick_seq,
            kind,
        });
        Ok(Some(true))
    }

    fn pick_bend_part_sketch_line(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiBendPartPickKind>, String> {
        let Some((sketch, line_entity)) =
            self.pick_visible_sketch_line_entity(document, ray, tolerance, 0.15)?
        else {
            return Ok(None);
        };
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        let bodies: Vec<_> = evaluation.ordered_bodies().collect();
        let default_body = if bodies.len() == 1 {
            bodies[0]
                .body_reference_key(session.history(), guid)
                .ok()
                .map(|k| k.to_vec())
        } else {
            None
        };
        Ok(Some(GuiBendPartPickKind::BendLine {
            sketch,
            line_entity,
            default_body,
        }))
    }

    fn pick_bend_part_solid(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiBendPartPickKind>, String> {
        let Some(hex_key) = self.pick_part_body_hex(document, ray, tolerance)? else { return Ok(None); };
        let body = seed::decode_hex_key(&hex_key)?;
        Ok(Some(GuiBendPartPickKind::Solid(body)))
    }
}
