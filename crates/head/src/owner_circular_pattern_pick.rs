// SPDX-License-Identifier: GPL-2.0-only
//! Browser and viewport picking for Part Pattern Circular Pattern (#3918).
use super::seed;
use crate::owner::*;
use oblikovati_gui::{
    GuiCircularPatternAxisRef, GuiCircularPatternOriginAxis, GuiCircularPatternPick,
    GuiCircularPatternPickKind, GuiCircularPatternPickTarget, GuiCircularPatternPointRef,
};
use oblikovati_model::feature::{FeatureId, part::PartFeatureDefinition};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn handle_circular_pattern_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.circular_pattern.active {
            return Ok(None);
        }
        let target = self.create_features.circular_pattern.pick_target;
        let kind = match target {
            GuiCircularPatternPickTarget::Features => {
                if self.create_features.circular_pattern.editing == Some(feature) {
                    return Ok(None);
                }
                GuiCircularPatternPickKind::Feature(feature)
            }
            GuiCircularPatternPickTarget::RotationAxis => {
                let Some(axis_pick) = self.work_axis_pick_for_feature(document, feature)? else {
                    return Ok(None);
                };
                axis_pick
            }
            GuiCircularPatternPickTarget::BasePoint
            | GuiCircularPatternPickTarget::OccurrenceBase => {
                let Some(pt_pick) = self.work_point_pick_for_feature(document, feature)? else {
                    return Ok(None);
                };
                pt_pick
            }
            _ => return Ok(None),
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_browser_feature_selection(feature)
            .map_err(|cause| cause.to_string())?;
        self.record_circular_pattern_pick(document, kind)?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn pick_circular_pattern_origin_axis(
        &mut self,
        axis: GuiCircularPatternOriginAxis,
    ) -> Result<bool, String> {
        if !self.create_features.circular_pattern.active {
            return Ok(false);
        }
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let kind = GuiCircularPatternPickKind::Axis {
            axis_ref: GuiCircularPatternAxisRef::Origin(axis),
            origin: [0.0; 3],
            direction: axis.direction(),
            label: axis.label().to_string(),
        };
        self.record_circular_pattern_pick(document, kind)?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_circular_pattern_origin_center(&mut self) -> Result<bool, String> {
        if !self.create_features.circular_pattern.active {
            return Ok(false);
        }
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let kind = GuiCircularPatternPickKind::Point {
            point_ref: GuiCircularPatternPointRef::OriginCenter,
            label: "Center Point".to_string(),
        };
        self.record_circular_pattern_pick(document, kind)?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_circular_pattern_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.circular_pattern.active {
            return Ok(None);
        }
        let target = self.create_features.circular_pattern.pick_target;
        let kind = match target {
            GuiCircularPatternPickTarget::Boundary => {
                self.pick_circular_boundary_face_on_ray(document, ray, tolerance)?
            }
            GuiCircularPatternPickTarget::IrregularMember(row) => {
                self.pick_circular_irregular_occurrence_on_ray(document, ray, row)?
            }
            _ => None,
        };
        let Some(kind) = kind else {
            return Ok(None);
        };
        self.record_circular_pattern_pick(document, kind)?;
        Ok(Some(true))
    }

    fn record_circular_pattern_pick(
        &mut self,
        document: u64,
        kind: GuiCircularPatternPickKind,
    ) -> Result<(), String> {
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.create_features.circular_pattern.pick_seq = self
            .create_features
            .circular_pattern
            .pick_seq
            .saturating_add(1);
        self.create_features.circular_pattern.pick = Some(GuiCircularPatternPick {
            document,
            generation,
            sequence: self.create_features.circular_pattern.pick_seq,
            kind,
        });
        Ok(())
    }

    fn work_axis_pick_for_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<GuiCircularPatternPickKind>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let evaluation = self.part_scenes.current(session)?;
        let Ok(axis) = evaluation.datum_evaluation().axis(feature) else {
            return Ok(None);
        };
        let label = session
            .snapshot()
            .work_geometry
            .get(feature)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("Work Axis{}", feature.0));
        Ok(Some(GuiCircularPatternPickKind::Axis {
            axis_ref: GuiCircularPatternAxisRef::WorkAxis(feature),
            origin: axis.origin(),
            direction: axis.direction(),
            label,
        }))
    }

    fn work_point_pick_for_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<GuiCircularPatternPickKind>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let evaluation = self.part_scenes.current(session)?;
        if evaluation.datum_evaluation().point(feature).is_err() {
            return Ok(None);
        }
        let label = session
            .snapshot()
            .work_geometry
            .get(feature)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("Work Point{}", feature.0));
        Ok(Some(GuiCircularPatternPickKind::Point {
            point_ref: GuiCircularPatternPointRef::WorkPoint(feature),
            label,
        }))
    }

    fn pick_circular_boundary_face_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiCircularPatternPickKind>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(feature, face_key) = picked.target
        else {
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
        let Some(body) = evaluation.body(feature) else {
            return Ok(None);
        };
        if body.face_plane(session.history(), guid, &face_key).is_err() {
            return Ok(None);
        }
        Ok(Some(GuiCircularPatternPickKind::BoundaryFace {
            face_key,
            label: "1 Boundary".to_string(),
        }))
    }

    fn pick_circular_irregular_occurrence_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        row: usize,
    ) -> Result<Option<GuiCircularPatternPickKind>, String> {
        let Some(preview) = &self.create_features.circular_pattern.preview else {
            return Ok(None);
        };
        let request = preview.request.clone();
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        let evaluation = self.part_scenes.current(session)?;
        let datums = evaluation.datum_evaluation();
        let Some(inputs) = seed::request_to_inputs(&datums, &request) else {
            return Ok(None);
        };
        let Ok(definition) = oblikovati_automation::build_circular_pattern_definition(&inputs)
        else {
            return Ok(None);
        };
        let Ok(angles) = definition.occurrence_angles(&snapshot.parameters) else {
            return Ok(None);
        };
        if angles.is_empty() {
            return Ok(None);
        }
        let seed_center =
            source_seed_center(snapshot, &datums, &request.sources).unwrap_or([0.0, 0.0, 2.0]);
        let mut best: Option<(f64, u32, f64)> = None;
        for (member_index, _, radians) in angles {
            let center = seed::rotate_point(seed_center, inputs.origin, inputs.direction, radians);
            let dist = point_to_ray_distance(center, ray);
            if best.is_none_or(|(best_d, _, _)| dist < best_d) {
                best = Some((dist, member_index, radians.to_degrees()));
            }
        }
        let Some((_, member_index, angle_degrees)) = best else {
            return Ok(None);
        };
        Ok(Some(GuiCircularPatternPickKind::IrregularMember {
            row,
            member_index,
            angle_degrees,
        }))
    }
}

fn source_seed_center(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    datums: &oblikovati_model::feature::work_geometry::WorkGeometryEvaluation,
    sources: &[FeatureId],
) -> Option<[f64; 3]> {
    let first_id = *sources.first()?;
    let feature = snapshot.work_geometry.get(first_id).ok()?;
    match feature.definition() {
        PartFeatureDefinition::SketchEmboss(emboss) => {
            let resolved = emboss.resolve_for_replay(snapshot, datums).ok()?;
            Some(resolved.sketch.plane.recipe().origin)
        }
        _ => None,
    }
}

fn point_to_ray_distance(point: [f64; 3], ray: [[f64; 3]; 2]) -> f64 {
    let [a, b] = ray;
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len_sq = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if len_sq <= 1e-18 {
        return ((point[0] - a[0]).powi(2) + (point[1] - a[1]).powi(2) + (point[2] - a[2]).powi(2))
            .sqrt();
    }
    let ap = [point[0] - a[0], point[1] - a[1], point[2] - a[2]];
    let t = (ap[0] * d[0] + ap[1] * d[1] + ap[2] * d[2]) / len_sq;
    let closest = [a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2]];
    ((point[0] - closest[0]).powi(2)
        + (point[1] - closest[1]).powi(2)
        + (point[2] - closest[2]).powi(2))
    .sqrt()
}
