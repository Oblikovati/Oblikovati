// SPDX-License-Identifier: GPL-2.0-only
//! Viewport & browser picking for Repair Bodies entry and Repair environment tools (#3918).
use super::super::*;
use crate::owner::browser_selection::ChosenModelEdge;
use oblikovati_gui::{GuiRepairBodiesPick, GuiRepairReverseMode, GuiRepairToolKind};
use oblikovati_model::feature::{
    FeatureId, imported_model::ImportMode, part::PartFeatureDefinition,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};

const PATCH_PREVIEW_GREEN: [f32; 4] = [0.18, 0.80, 0.32, 0.58];

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_repair_bodies_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if self.create_features.repair_bodies.dialog_active {
            return self.pick_repair_entry_body(document, ray, tolerance);
        }
        let Some((env_doc, feature, tool, reverse_mode)) = self
            .create_features
            .repair_bodies
            .env
            .as_ref()
            .map(|env| (env.document, env.feature, env.active_tool, env.reverse_mode))
        else {
            return Ok(None);
        };
        if env_doc != document {
            return Ok(None);
        }
        match tool {
            GuiRepairToolKind::Unstitch => self.pick_repair_face(document, feature, ray, tolerance),
            GuiRepairToolKind::ReverseNormal if reverse_mode == GuiRepairReverseMode::Face => {
                self.pick_repair_face(document, feature, ray, tolerance)
            }
            GuiRepairToolKind::Stitch => self.pick_repair_body_for_stitch(document, feature, ray),
            GuiRepairToolKind::HealErrors => self.pick_repair_body_for_heal(document, feature, ray),
            GuiRepairToolKind::BoundaryPatch => {
                self.pick_repair_patch_edge(document, feature, ray, tolerance)
            }
            _ => Ok(None),
        }
    }

    pub(in crate::owner) fn try_select_repair_body_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<bool, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let generation = session.generation();
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let eval = self.part_scenes.current(session)?;
        let qualifying_body = eval
            .body(feature)
            .map(|body| self.resolve_qualifying_repair_body(document, session, guid, body, feature))
            .transpose()?
            .flatten();
        self.create_features.repair_bodies.pick_seq = self
            .create_features
            .repair_bodies
            .pick_seq
            .saturating_add(1);
        self.create_features.repair_bodies.pick = Some(GuiRepairBodiesPick {
            document,
            generation,
            sequence: self.create_features.repair_bodies.pick_seq,
            qualifying_body,
        });
        Ok(true)
    }

    fn resolve_qualifying_repair_body(
        &self,
        document: u64,
        session: &oblikovati_session::DocumentSession<O>,
        guid: oblikovati_model::identity::DocumentGuid,
        body: &oblikovati_martensite::NamedSolid,
        feature: FeatureId,
    ) -> Result<Option<(Vec<u8>, String)>, String> {
        let Some(feat) = super::find_feature(session.snapshot(), feature) else {
            return Ok(None);
        };
        let is_converted_import = matches!(
            feat.definition(),
            PartFeatureDefinition::ImportedModel(def)
                if def.import_mode() == ImportMode::ConvertModel
        );
        if !is_converted_import || body.is_surface() {
            return Ok(None);
        }
        let key = body.body_reference_key(session.history(), guid)?.to_vec();
        let key_hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        let display_name = self
            .files
            .body_display_metadata(document, &key_hex)
            .ok()
            .and_then(|(name, _)| name.map(str::to_owned))
            .unwrap_or_else(|| "Solid1:1".into());
        Ok(Some((key, display_name)))
    }

    fn pick_repair_entry_body(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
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
            return Ok(Some(false));
        };
        let feature = match picked.target {
            crate::part_scene::pick_candidates::PickTarget::Face(feature, _)
            | crate::part_scene::pick_candidates::PickTarget::Body(feature, _) => feature,
            _ => return Ok(Some(false)),
        };
        self.try_select_repair_body_feature(document, feature)
            .map(Some)
    }

    fn pick_repair_face(
        &mut self,
        document: u64,
        repair_feature: FeatureId,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(Some(false));
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(feature, face_key) = picked.target
        else {
            return Ok(Some(false));
        };
        if feature != repair_feature {
            return Ok(Some(false));
        }
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let eval = self.part_scenes.current(session)?;
        let Some(body) = eval.body(repair_feature) else {
            return Ok(Some(false));
        };
        let face_index = body.repair_face_index_of_key(session.history(), guid, &face_key)?;
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.selected_face_index = Some(face_index);
            env.selected_face_key = Some(face_key);
        }
        Ok(Some(true))
    }

    fn pick_repair_body_for_stitch(
        &mut self,
        document: u64,
        repair_feature: FeatureId,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.ray_hits_feature(document, repair_feature, ray)? {
            return Ok(Some(false));
        }
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.stitch_body_selected = true;
        }
        Ok(Some(true))
    }

    fn pick_repair_body_for_heal(
        &mut self,
        document: u64,
        repair_feature: FeatureId,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.ray_hits_feature(document, repair_feature, ray)? {
            return Ok(Some(false));
        }
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.heal_selected_bodies = 1;
        }
        Ok(Some(true))
    }

    fn ray_hits_feature(
        &self,
        document: u64,
        target: FeatureId,
        ray: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
            oblikovati_session::selection::SelectionKind::Body,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) = candidates.resolve_hit(&allowed, &self.ambient_selection, 0.0)
        else {
            return Ok(false);
        };
        Ok(matches!(
            picked.target,
            crate::part_scene::pick_candidates::PickTarget::Face(feature, _)
                | crate::part_scene::pick_candidates::PickTarget::Body(feature, _)
                if feature == target
        ))
    }

    fn pick_repair_patch_edge(
        &mut self,
        document: u64,
        repair_feature: FeatureId,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let (generation, edge_key) = {
            let workspace = self.files.workspace();
            let session = workspace
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let generation = session.generation();
            let guid = workspace
                .identity(document)
                .map_err(|cause| cause.to_string())?
                .internal_name;
            let eval = self.part_scenes.current(session)?;
            let Some(body) = eval.body(repair_feature) else {
                return Ok(Some(false));
            };
            let pick_tol = tolerance.unwrap_or(0.35).max(0.35);
            let mut best: Option<(f64, f64, Vec<u8>)> = None;
            for hit in body.edge_hits_on_ray(session.history(), guid, ray, pick_tol)? {
                if hit.distance > pick_tol {
                    continue;
                }
                let better = best.as_ref().is_none_or(|(dist, reach, _)| {
                    hit.distance < *dist - 1.0e-5
                        || ((hit.distance - *dist).abs() <= 1.0e-5 && hit.reach < *reach)
                });
                if better {
                    best = Some((hit.distance, hit.reach, hit.key));
                }
            }
            let Some((_, _, edge_key)) = best else {
                return Ok(Some(false));
            };
            (generation, edge_key)
        };
        let edges = {
            let Some(env) = self.create_features.repair_bodies.env.as_mut() else {
                return Ok(Some(false));
            };
            if !env.patch_edges.contains(&edge_key) {
                env.patch_edges.push(edge_key);
            }
            env.patch_edges.clone()
        };
        self.model_edges.clear();
        for key in &edges {
            self.model_edges.push(ChosenModelEdge {
                document,
                generation,
                feature: repair_feature,
                key: key.clone(),
            });
        }
        self.selected_edge_outlines = None;
        self.refresh_repair_patch_preview(document, generation, repair_feature, &edges)?;
        Ok(Some(true))
    }

    fn refresh_repair_patch_preview(
        &mut self,
        document: u64,
        generation: u64,
        repair_feature: FeatureId,
        edges: &[Vec<u8>],
    ) -> Result<(), String> {
        if edges.len() < 2 {
            self.clear_extrusion_preview();
            if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
                env.patch_preview_active = false;
            }
            return Ok(());
        }
        let triangles = {
            let workspace = self.files.workspace();
            let session = workspace
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let guid = workspace
                .identity(document)
                .map_err(|cause| cause.to_string())?
                .internal_name;
            let eval = self.part_scenes.current(session)?;
            let Some(body) = eval.body(repair_feature) else {
                return Ok(());
            };
            body.repair_boundary_patch_triangles(
                session.history(),
                guid,
                edges,
                oblikovati_martensite::PrismMeshOptions {
                    chord_error: 0.02,
                    angular_error: 0.25,
                },
            )?
        };
        if triangles.is_empty() {
            self.clear_extrusion_preview();
            if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
                env.patch_preview_active = false;
            }
            return Ok(());
        }
        let vp_tris: Vec<ViewportTriangle> = triangles
            .into_iter()
            .map(|tri| ViewportTriangle {
                positions: tri
                    .positions
                    .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]),
                normals: tri
                    .normals
                    .map(|ns| ns.map(|n| [n[0] as f32, n[1] as f32, n[2] as f32])),
                color: PATCH_PREVIEW_GREEN,
                face_index: None,
            })
            .collect();
        let scene = ViewportScene {
            background: [0.0, 0.0, 0.0],
            triangles: vp_tris,
        };
        self.extrusion_preview = Some((
            document,
            generation,
            scene,
            super::super::owner_extrusion_preview::PreviewKind::Additive,
        ));
        self.part_scenes.invalidate_presentation();
        if let Some(env) = self.create_features.repair_bodies.env.as_mut() {
            env.patch_preview_active = true;
        }
        Ok(())
    }
}
