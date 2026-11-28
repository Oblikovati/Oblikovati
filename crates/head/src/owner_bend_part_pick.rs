// SPDX-License-Identifier: GPL-2.0-only
//! Viewport geometry picking (sketch bend lines and solids) for Part Modify Bend Part (#3918).
use super::seed;
use crate::owner::*;
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::{GuiBendPartPick, GuiBendPartPickKind, GuiBendPartPickMode};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlacement},
    sketch::SketchEntityId,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_bend_part_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.bend_part.active {
            return Ok(None);
        }
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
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
        let visible_sketches: Vec<(DocumentSketchId, SketchPlacement)> = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .sketches
                .sketches()
                .iter()
                .filter(|placed| placed.visible())
                .map(|placed| (placed.id(), placed.placement()))
                .collect()
        };
        let base_datums = self
            .part_scenes
            .datum_evaluation(&mut self.files, document)?;
        let hit_tol = tolerance.unwrap_or(0.08).max(0.15);
        let mut best: Option<(f64, DocumentSketchId, SketchEntityId)> = None;
        for (sketch_id, placement) in visible_sketches {
            let mut local_datums = base_datums.clone();
            let needs_face_lookup = {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                session
                    .snapshot()
                    .require_converged_resolved_sketch_with_datums(sketch_id, &local_datums)
                    .is_err()
            };
            if needs_face_lookup
                && let SketchPlacement::Face(ref face_ref) = placement
                && let Ok(current) = self.part_scenes.current_part_datums_for_face(
                    &mut self.files,
                    document,
                    face_ref,
                )
                && let Ok(session) = self.files.workspace().session(document)
                && let Ok(datums) = current.current(session)
            {
                local_datums = datums.clone();
            }
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Ok(resolved) = session
                .snapshot()
                .require_converged_resolved_sketch_with_datums(sketch_id, &local_datums)
            else {
                continue;
            };
            let geometry = resolved.sketch.geometry();
            for line in geometry.lines() {
                if !matches!(geometry.is_construction(line.id), Ok(false)) {
                    continue;
                }
                let (Ok(p0), Ok(p1)) = (
                    geometry.point(line.endpoints[0]),
                    geometry.point(line.endpoints[1]),
                ) else {
                    continue;
                };
                let (Ok(start), Ok(end)) = (
                    resolved.plane.to_model(p0.position),
                    resolved.plane.to_model(p1.position),
                ) else {
                    continue;
                };
                if let Some(frac) =
                    super::super::owner_sweep::ray_segment_fraction(ray, [start, end], hit_tol)
                {
                    let pt = [
                        start[0] + frac * (end[0] - start[0]),
                        start[1] + frac * (end[1] - start[1]),
                        start[2] + frac * (end[2] - start[2]),
                    ];
                    let depth = (pt[0] - ray[0][0]) * ray[1][0]
                        + (pt[1] - ray[0][1]) * ray[1][1]
                        + (pt[2] - ray[0][2]) * ray[1][2];
                    if best.as_ref().is_none_or(|(d, _, _)| depth < *d) {
                        best = Some((depth, sketch_id, line.id));
                    }
                }
            }
        }
        let Some((_, sketch, line_entity)) = best else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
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
        let allowed = oblikovati_session::selection::SelectionFilter::only([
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
        let crate::part_scene::pick_candidates::PickTarget::Body(_, hex_key) = picked.target else {
            return Ok(None);
        };
        let body = seed::decode_hex_key(&hex_key)?;
        Ok(Some(GuiBendPartPickKind::Solid(body)))
    }
}
