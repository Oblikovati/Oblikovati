// SPDX-License-Identifier: GPL-2.0-only
//! Browser and viewport picking for Part Pattern Sketch Driven Pattern (#3918).
use super::seed;
use crate::owner::*;
use oblikovati_gui::{
    GuiSketchDrivenPatternBasePoint, GuiSketchDrivenPatternPick, GuiSketchDrivenPatternPickKind,
    GuiSketchDrivenPatternPickTarget,
};
use oblikovati_model::{feature::FeatureId, identity::ReferenceEnvelope};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn handle_sketch_driven_pattern_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.sketch_driven_pattern.active {
            return Ok(None);
        }
        let target = self.create_features.sketch_driven_pattern.pick_target;
        let kind = match target {
            GuiSketchDrivenPatternPickTarget::Features => {
                if self.create_features.sketch_driven_pattern.editing == Some(feature) {
                    return Ok(None);
                }
                let (target_body, target_body_label) = self.primary_solid_for_document(document)?;
                GuiSketchDrivenPatternPickKind::Feature {
                    id: feature,
                    target_body,
                    target_body_label,
                }
            }
            GuiSketchDrivenPatternPickTarget::Solids => {
                let Some((body, label)) = self.sdp_solid_for_feature(document, feature)? else {
                    return Ok(None);
                };
                GuiSketchDrivenPatternPickKind::Solid { body, label }
            }
            _ => return Ok(None),
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_browser_feature_selection(feature)
            .map_err(|cause| cause.to_string())?;
        self.record_sdp_pick(document, kind)?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn handle_sketch_driven_pattern_browser_body(
        &mut self,
        document: u64,
        hex_key: &str,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.sketch_driven_pattern.active {
            return Ok(None);
        }
        if self.create_features.sketch_driven_pattern.pick_target
            != GuiSketchDrivenPatternPickTarget::Solids
        {
            return Ok(None);
        }
        let body = seed::decode_hex(hex_key)?;
        let label = self.sdp_solid_label(document, hex_key);
        self.record_sdp_pick(
            document,
            GuiSketchDrivenPatternPickKind::Solid { body, label },
        )?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn pick_sketch_driven_pattern_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.sketch_driven_pattern.active {
            return Ok(None);
        }
        let target = self.create_features.sketch_driven_pattern.pick_target;
        let kind = match target {
            GuiSketchDrivenPatternPickTarget::Features => {
                self.pick_sdp_feature_on_ray(document, ray, tolerance)?
            }
            GuiSketchDrivenPatternPickTarget::ReferenceFace => {
                self.pick_sdp_face_on_ray(document, ray, tolerance)?
            }
            GuiSketchDrivenPatternPickTarget::BasePoint => {
                self.pick_sdp_vertex_on_ray(document, ray, tolerance)?
            }
            GuiSketchDrivenPatternPickTarget::Solids => {
                self.pick_sdp_solid_on_ray(document, ray, tolerance)?
            }
            GuiSketchDrivenPatternPickTarget::SketchPoints => None,
        };
        let Some(kind) = kind else {
            return Ok(None);
        };
        self.record_sdp_pick(document, kind)?;
        Ok(Some(true))
    }

    fn record_sdp_pick(
        &mut self,
        document: u64,
        kind: GuiSketchDrivenPatternPickKind,
    ) -> Result<(), String> {
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.create_features.sketch_driven_pattern.pick_seq = self
            .create_features
            .sketch_driven_pattern
            .pick_seq
            .saturating_add(1);
        self.create_features.sketch_driven_pattern.pick = Some(GuiSketchDrivenPatternPick {
            document,
            generation,
            sequence: self.create_features.sketch_driven_pattern.pick_seq,
            kind,
        });
        Ok(())
    }

    fn pick_sdp_feature_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSketchDrivenPatternPickKind>, String> {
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
        let crate::part_scene::pick_candidates::PickTarget::Face(owner_feature, face_key) =
            picked.target
        else {
            return Ok(None);
        };
        let feature = ReferenceEnvelope::decode(&face_key)
            .ok()
            .map(|env| FeatureId(env.context))
            .filter(|id| *id != FeatureId(0))
            .unwrap_or(owner_feature);
        if self.create_features.sketch_driven_pattern.editing == Some(feature) {
            return Ok(None);
        }
        let (target_body, target_body_label) = self.primary_solid_for_document(document)?;
        Ok(Some(GuiSketchDrivenPatternPickKind::Feature {
            id: feature,
            target_body,
            target_body_label,
        }))
    }

    fn pick_sdp_face_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSketchDrivenPatternPickKind>, String> {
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
        let crate::part_scene::pick_candidates::PickTarget::Face(_, face_key) = picked.target
        else {
            return Ok(None);
        };
        Ok(Some(GuiSketchDrivenPatternPickKind::ReferenceFace {
            face: face_key,
            label: "1 Face".to_string(),
        }))
    }

    fn pick_sdp_vertex_on_ray(
        &self,
        document: u64,
        ray: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<GuiSketchDrivenPatternPickKind>, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.part_scenes.current(session)?;
        let tolerance = depth_window.unwrap_or(0.25).max(0.25);
        let mut best: Option<(f64, f64, Vec<u8>)> = None;
        for (_, body) in evaluation.ordered_body_outputs() {
            let Ok(keys) = body.subentity_reference_keys(session.history(), guid) else {
                continue;
            };
            for key in keys {
                let Ok(envelope) = ReferenceEnvelope::decode(&key) else {
                    continue;
                };
                if envelope.kind != 3 {
                    continue;
                }
                let Ok(position) = body.frame_origin(session.history(), guid, &key) else {
                    continue;
                };
                let Some((dist, reach)) = ray_point_distance(ray, position) else {
                    continue;
                };
                if dist <= tolerance
                    && best.as_ref().is_none_or(|(d, r, _)| {
                        dist < *d - 1.0e-6 || ((dist - *d).abs() <= 1.0e-6 && reach < *r)
                    })
                {
                    best = Some((dist, reach, key));
                }
            }
        }
        Ok(
            best.map(|(_, _, key)| GuiSketchDrivenPatternPickKind::BasePoint {
                point: GuiSketchDrivenPatternBasePoint::Vertex(key),
                label: "1 Point".to_string(),
            }),
        )
    }

    fn pick_sdp_solid_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiSketchDrivenPatternPickKind>, String> {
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
        let body = seed::decode_hex(&hex_key)?;
        let label = self.sdp_solid_label(document, &hex_key);
        Ok(Some(GuiSketchDrivenPatternPickKind::Solid { body, label }))
    }

    fn primary_solid_for_document(
        &self,
        document: u64,
    ) -> Result<(Option<Vec<u8>>, Option<String>), String> {
        let rows = self.part_scenes.body_rows(&self.files, document)?;
        let Some(row) = rows.iter().find(|r| !r.surface) else {
            return Ok((None, None));
        };
        let bytes = seed::decode_hex(&row.key)?;
        Ok((Some(bytes), Some(row.name.clone())))
    }

    fn sdp_solid_for_feature(
        &self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<(Vec<u8>, String)>, String> {
        let rows = self.part_scenes.body_rows(&self.files, document)?;
        let Some(row) = rows.iter().find(|r| !r.surface && r.feature == feature) else {
            return Ok(None);
        };
        let bytes = seed::decode_hex(&row.key)?;
        Ok(Some((bytes, row.name.clone())))
    }

    fn sdp_solid_label(&self, document: u64, hex_key: &str) -> String {
        self.part_scenes
            .body_rows(&self.files, document)
            .ok()
            .and_then(|rows| rows.into_iter().find(|r| r.key == hex_key).map(|r| r.name))
            .unwrap_or_else(|| "1 Solid".to_string())
    }
}

fn ray_point_distance(ray: [[f64; 3]; 2], point: [f64; 3]) -> Option<(f64, f64)> {
    let dir = [
        ray[1][0] - ray[0][0],
        ray[1][1] - ray[0][1],
        ray[1][2] - ray[0][2],
    ];
    let len_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if !len_sq.is_finite() || len_sq <= 1.0e-12 {
        return None;
    }
    let len = len_sq.sqrt();
    let unit = [dir[0] / len, dir[1] / len, dir[2] / len];
    let to_pt = [
        point[0] - ray[0][0],
        point[1] - ray[0][1],
        point[2] - ray[0][2],
    ];
    let reach = to_pt[0] * unit[0] + to_pt[1] * unit[1] + to_pt[2] * unit[2];
    if reach < 0.0 {
        return None;
    }
    let closest = [
        ray[0][0] + unit[0] * reach,
        ray[0][1] + unit[1] * reach,
        ray[0][2] + unit[2] * reach,
    ];
    let dx = point[0] - closest[0];
    let dy = point[1] - closest[1];
    let dz = point[2] - closest[2];
    Some(((dx * dx + dy * dy + dz * dz).sqrt(), reach))
}
