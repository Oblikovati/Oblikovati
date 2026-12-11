// SPDX-License-Identifier: GPL-2.0-only
//! Browser feature/origin and 3D viewport picking for Part Rectangular Pattern (#3918).
use oblikovati_gui::{
    GuiPatternSelectionTarget, GuiRectangularPatternPick, GuiRectangularPatternPickPayload,
};
use oblikovati_model::{feature::FeatureId, identity::ReferenceEnvelope};

impl_desktop_owner! {
    pub(in crate::owner) fn handle_rectangular_pattern_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<bool, String> {
        if !self.create_features.rectangular_pattern.active {
            return Ok(false);
        }
        let target = self.create_features.rectangular_pattern.target;
        match target {
            GuiPatternSelectionTarget::Features => {
                self.publish_rectangular_pattern_pick(
                    document,
                    GuiPatternSelectionTarget::Features,
                    GuiRectangularPatternPickPayload::Feature(feature),
                )?;
                Ok(true)
            }
            GuiPatternSelectionTarget::DirectionA | GuiPatternSelectionTarget::DirectionB => {
                let is_axis = self
                    .files
                    .workspace()
                    .session(document)
                    .ok()
                    .and_then(|s| s.snapshot().work_geometry.get(feature).ok().cloned())
                    .is_some_and(|f| {
                        matches!(
                            f.definition(),
                            oblikovati_model::feature::part::PartFeatureDefinition::Axis(_)
                                | oblikovati_model::feature::part::PartFeatureDefinition::AxisThroughPoints(_)
                        )
                    });
                if is_axis {
                    self.publish_rectangular_pattern_pick(
                        document,
                        target,
                        GuiRectangularPatternPickPayload::Direction(oblikovati_gui::declarative::view_models::feature::PatternDirectionRef::WorkAxis(
                            feature,
                        )),
                    )?;
                    return Ok(true);
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    pub(in crate::owner) fn pick_rectangular_pattern_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.rectangular_pattern.active {
            return Ok(None);
        }
        let target = self.create_features.rectangular_pattern.target;
        match target {
            GuiPatternSelectionTarget::Boundary => {
                if let Some(face_key) = self.pick_planar_face_for_pattern(document, ray)? {
                    self.publish_rectangular_pattern_pick(
                        document,
                        GuiPatternSelectionTarget::Boundary,
                        GuiRectangularPatternPickPayload::BoundaryFace(face_key),
                    )?;
                    return Ok(Some(true));
                }
                Ok(Some(false))
            }
            GuiPatternSelectionTarget::IrregularMember { .. } => {
                if let Some(cell) = self.pick_preview_occurrence_on_ray(ray, depth_window) {
                    self.publish_rectangular_pattern_pick(
                        document,
                        target,
                        GuiRectangularPatternPickPayload::IrregularMember(cell),
                    )?;
                    return Ok(Some(true));
                }
                Ok(Some(false))
            }
            GuiPatternSelectionTarget::Features => {
                if let Some(feature_id) = self.pick_feature_on_ray(document, ray)? {
                    self.publish_rectangular_pattern_pick(
                        document,
                        GuiPatternSelectionTarget::Features,
                        GuiRectangularPatternPickPayload::Feature(feature_id),
                    )?;
                    return Ok(Some(true));
                }
                Ok(Some(false))
            }
            GuiPatternSelectionTarget::DirectionA | GuiPatternSelectionTarget::DirectionB => {
                if let Some(dir) = self.pick_straight_edge_direction(document, ray, depth_window)? {
                    self.publish_rectangular_pattern_pick(
                        document,
                        target,
                        GuiRectangularPatternPickPayload::Direction(oblikovati_gui::declarative::view_models::feature::PatternDirectionRef::Custom(
                            dir,
                        )),
                    )?;
                    return Ok(Some(true));
                }
                Ok(Some(false))
            }
            GuiPatternSelectionTarget::OccurrenceBase => {
                if let Some(point) =
                    self.pick_vertex_for_pattern_base(document, ray, depth_window)?
                {
                    self.publish_rectangular_pattern_pick(
                        document,
                        GuiPatternSelectionTarget::OccurrenceBase,
                        GuiRectangularPatternPickPayload::OccurrenceBase(oblikovati_gui::declarative::view_models::feature::PatternPointRef::Point(
                            point,
                        )),
                    )?;
                    return Ok(Some(true));
                }
                Ok(Some(false))
            }
        }
    }

    pub(super) fn publish_rectangular_pattern_pick(
        &mut self,
        document: u64,
        target: GuiPatternSelectionTarget,
        payload: GuiRectangularPatternPickPayload,
    ) -> Result<(), String> {
        let generation = self.workspace_session(document)?
            .generation();
        self.create_features.rectangular_pattern.pick_seq = self
            .create_features
            .rectangular_pattern
            .pick_seq
            .saturating_add(1);
        self.create_features.rectangular_pattern.pick = Some(GuiRectangularPatternPick {
            document,
            generation,
            sequence: self.create_features.rectangular_pattern.pick_seq,
            target,
            payload,
        });
        Ok(())
    }

    fn pick_planar_face_for_pattern(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<Vec<u8>>, String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        let mut best: Option<(f64, Vec<u8>)> = None;
        for (_, body) in evaluation.ordered_body_outputs() {
            for (face_key, reach) in body.face_hits_on_line(session.history(), guid, ray)? {
                if body.face_plane(session.history(), guid, &face_key).is_ok()
                    && best.as_ref().is_none_or(|(d, _)| reach < *d)
                {
                    best = Some((reach, face_key));
                }
            }
        }
        Ok(best.map(|(_, key)| key))
    }

    fn pick_feature_on_ray(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<FeatureId>, String> {
        let Some((body_feature, face_key)) =
            self.part_scenes.face_on_line(&self.files, document, ray)?
        else {
            return Ok(None);
        };
        if let Ok(env) = ReferenceEnvelope::decode(&face_key)
            && env.context > 0
        {
            return Ok(Some(FeatureId(env.context)));
        }
        Ok(Some(body_feature))
    }

    fn pick_preview_occurrence_on_ray(
        &self,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Option<[i64; 2]> {
        let tol = depth_window.unwrap_or(0.35).max(0.35);
        let mut best: Option<(f64, [i64; 2])> = None;
        for &(offset, center) in &self.create_features.rectangular_pattern.preview_occurrences {
            if let Some((dist, _)) =
                super::super::owner_work_point::pick::ray_point_distance(ray, center)
                && dist <= tol
                && best.is_none_or(|(d, _)| dist < d)
            {
                best = Some((dist, offset));
            }
        }
        best.map(|(_, cell)| cell)
    }

    fn nearest_body_vec_hit(
        &self,
        document: u64,
        mut visit: impl FnMut(
            &oblikovati_martensite::NamedSolid,
            &oblikovati_model::history::DocumentEditHistory,
            oblikovati_model::identity::DocumentGuid,
            &mut Option<(f64, [f64; 3])>,
        ) -> Result<(), String>,
    ) -> Result<Option<[f64; 3]>, String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        let mut best: Option<(f64, [f64; 3])> = None;
        for (_, body) in evaluation.ordered_body_outputs() {
            visit(body, session.history(), guid, &mut best)?;
        }
        Ok(best.map(|(_, vec)| vec))
    }

    fn pick_straight_edge_direction(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<[f64; 3]>, String> {
        let tol = depth_window.unwrap_or(0.15).max(0.10);
        self.nearest_body_vec_hit(document, |body, history, guid, best| {
            for hit in body.edge_hits_on_ray(history, guid, ray, tol)? {
                if let Some(edge_axis) = body.edge_axis(history, guid, &hit.key)?
                    && edge_axis.kind == oblikovati_martensite::AnalyticEdgeAxisKind::Straight
                    && best.is_none_or(|(d, _)| hit.distance < d)
                {
                    *best = Some((hit.distance, edge_axis.line.direction()));
                }
            }
            Ok(())
        })
    }

    fn pick_vertex_for_pattern_base(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<[f64; 3]>, String> {
        let tol = depth_window.unwrap_or(0.25).max(0.25);
        self.nearest_body_vec_hit(document, |body, history, guid, best| {
            for hit in body.vertex_hits_on_ray(history, guid, ray, tol)? {
                if best.is_none_or(|(d, _)| hit.distance < d) {
                    *best = Some((hit.distance, hit.position));
                }
            }
            Ok(())
        })
    }
}
