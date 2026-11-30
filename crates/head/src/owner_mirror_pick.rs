// SPDX-License-Identifier: GPL-2.0-only
//! Browser and viewport picking for Part Pattern Mirror (features, solids, surfaces, planes, #3918).
use super::seed;
use crate::owner::*;
use oblikovati_gui::{GuiMirrorPick, GuiMirrorPickKind, GuiMirrorPickTarget, GuiMirrorPlaneRef};
use oblikovati_model::feature::{FeatureId, work_plane::WorkPlaneResolver};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn handle_mirror_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.mirror.active {
            return Ok(None);
        }
        let target = self.create_features.mirror.pick_target;
        let kind = match target {
            GuiMirrorPickTarget::Features => {
                if self.create_features.mirror.editing == Some(feature) {
                    return Ok(None);
                }
                GuiMirrorPickKind::Feature(feature)
            }
            GuiMirrorPickTarget::Surfaces => {
                if !self.feature_produces_surface(document, feature)? {
                    return Ok(None);
                }
                GuiMirrorPickKind::Surface(feature)
            }
            GuiMirrorPickTarget::Solids => {
                let Some((body, label)) = self.solid_for_feature(document, feature)? else {
                    return Ok(None);
                };
                GuiMirrorPickKind::Solid { body, label }
            }
            GuiMirrorPickTarget::MirrorPlane => {
                let Some(plane_pick) = self.work_plane_pick_for_feature(document, feature)? else {
                    return Ok(None);
                };
                plane_pick
            }
        };
        // Keep the clicked browser row visually highlighted (e.g. OffsetSrf1 in Scenario 4).
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_browser_feature_selection(feature)
            .map_err(|cause| cause.to_string())?;
        self.record_mirror_pick(document, kind)?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn handle_mirror_browser_body(
        &mut self,
        document: u64,
        feature: FeatureId,
        hex_key: &str,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.mirror.active {
            return Ok(None);
        }
        let target = self.create_features.mirror.pick_target;
        let kind = match target {
            GuiMirrorPickTarget::Solids => {
                let body = seed::decode_hex(hex_key)?;
                let label = self.solid_label_for_key(document, hex_key);
                GuiMirrorPickKind::Solid { body, label }
            }
            GuiMirrorPickTarget::Surfaces => {
                if !self.feature_produces_surface(document, feature)? {
                    return Ok(None);
                }
                GuiMirrorPickKind::Surface(feature)
            }
            _ => return Ok(None),
        };
        self.record_mirror_pick(document, kind)?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn pick_mirror_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.mirror.active {
            return Ok(None);
        }
        let target = self.create_features.mirror.pick_target;
        let kind = match target {
            GuiMirrorPickTarget::Solids => {
                self.pick_mirror_solid_on_ray(document, ray, tolerance)?
            }
            GuiMirrorPickTarget::Surfaces => {
                self.pick_mirror_surface_on_ray(document, ray, tolerance)?
            }
            GuiMirrorPickTarget::MirrorPlane => {
                self.pick_mirror_plane_on_ray(document, ray, tolerance)?
            }
            GuiMirrorPickTarget::Features => {
                self.pick_mirror_feature_on_ray(document, ray, tolerance)?
            }
        };
        let Some(kind) = kind else {
            return Ok(None);
        };
        self.record_mirror_pick(document, kind)?;
        Ok(Some(true))
    }

    fn record_mirror_pick(&mut self, document: u64, kind: GuiMirrorPickKind) -> Result<(), String> {
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.create_features.mirror.pick_seq =
            self.create_features.mirror.pick_seq.saturating_add(1);
        self.create_features.mirror.pick = Some(GuiMirrorPick {
            document,
            generation,
            sequence: self.create_features.mirror.pick_seq,
            kind,
        });
        Ok(())
    }

    fn pick_mirror_solid_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiMirrorPickKind>, String> {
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
        let label = self.solid_label_for_key(document, &hex_key);
        Ok(Some(GuiMirrorPickKind::Solid { body, label }))
    }

    fn pick_mirror_surface_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiMirrorPickKind>, String> {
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
        let crate::part_scene::pick_candidates::PickTarget::Body(feature, _) = picked.target else {
            return Ok(None);
        };
        if !self.feature_produces_surface(document, feature)? {
            return Ok(None);
        }
        Ok(Some(GuiMirrorPickKind::Surface(feature)))
    }

    fn pick_mirror_plane_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiMirrorPickKind>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::WorkPlane,
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let mut candidates =
            self.part_scenes
                .part_candidates(&self.files, document, ray, &allowed)?;
        self.append_visible_plane_hits(document, ray, &mut candidates)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        match picked.target {
            crate::part_scene::pick_candidates::PickTarget::WorkPlane(feature) => {
                self.work_plane_pick_for_feature(document, feature)
            }
            crate::part_scene::pick_candidates::PickTarget::Face(feature, face_key) => {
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
                let Ok(plane) = body.face_plane(session.history(), guid, &face_key) else {
                    return Ok(None);
                };
                let origin = plane.recipe().origin;
                let normal = plane.normal();
                Ok(Some(GuiMirrorPickKind::Plane {
                    plane_ref: GuiMirrorPlaneRef::Custom { origin, normal },
                    origin,
                    normal,
                    label: "Planar Face".to_string(),
                }))
            }
            _ => Ok(None),
        }
    }

    fn pick_mirror_feature_on_ray(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<GuiMirrorPickKind>, String> {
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
        let feature = oblikovati_model::identity::ReferenceEnvelope::decode(&face_key)
            .ok()
            .map(|env| FeatureId(env.context))
            .filter(|id| *id != FeatureId(0))
            .unwrap_or(owner_feature);
        if self.create_features.mirror.editing == Some(feature) {
            return Ok(None);
        }
        Ok(Some(GuiMirrorPickKind::Feature(feature)))
    }

    fn feature_produces_surface(&self, document: u64, feature: FeatureId) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let evaluation = self.part_scenes.current(session)?;
        Ok(evaluation
            .bodies_for_feature(feature)
            .any(|body| body.is_surface()))
    }

    fn solid_for_feature(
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

    fn solid_label_for_key(&self, document: u64, hex_key: &str) -> String {
        self.part_scenes
            .body_rows(&self.files, document)
            .ok()
            .and_then(|rows| rows.into_iter().find(|r| r.key == hex_key).map(|r| r.name))
            .unwrap_or_else(|| "1 Solid".to_string())
    }

    fn work_plane_pick_for_feature(
        &self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<GuiMirrorPickKind>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let evaluated = self.part_scenes.current(session)?.datum_evaluation();
        let Ok(plane) = evaluated.plane(feature) else {
            return Ok(None);
        };
        let label = session
            .snapshot()
            .work_geometry
            .get(feature)
            .map(|f| f.name().to_string())
            .unwrap_or_else(|_| format!("Work Plane{}", feature.0));
        Ok(Some(GuiMirrorPickKind::Plane {
            plane_ref: GuiMirrorPlaneRef::WorkPlane(feature),
            origin: plane.recipe().origin,
            normal: plane.normal(),
            label,
        }))
    }
}
