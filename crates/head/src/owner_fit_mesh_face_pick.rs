// SPDX-License-Identifier: GPL-2.0-only
//! Mesh facet ray picking, brush expansion, and viewport highlighting for Fit Mesh Face (#3918).
use super::super::*;
use crate::owner::browser_selection::ChosenModelFace;
use oblikovati_gui::GuiFitMeshFacePick;
use oblikovati_model::feature::{imported_model::ImportedFileKind, part::PartFeatureDefinition};
use oblikovati_session::selection::{SelectionFilter, SelectionKind};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_fit_mesh_face_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let state = &self.create_features.fit_mesh_face;
        if !state.active || !state.selecting_facets {
            return Ok(None);
        }
        let brush_size = state.brush_size;
        let tol_cm = state.tolerance_cm;
        let allowed = SelectionFilter::only([SelectionKind::Face]);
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
        let is_mesh = session
            .snapshot()
            .work_geometry
            .get(feature)
            .ok()
            .is_some_and(|f| {
                matches!(
                    f.definition(),
                    PartFeatureDefinition::ImportedModel(def)
                        if def.file_kind() == ImportedFileKind::Stl
                )
            });
        if !is_mesh {
            return Ok(None);
        }
        let generation = session.generation();
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let eval = self.part_scenes.current(session)?;
        let Some(body) = eval.body(feature) else {
            return Ok(None);
        };
        let target_body = body.body_reference_key(session.history(), guid)?.to_vec();
        let facets =
            body.expand_mesh_brush_facets(session.history(), guid, &face_key, brush_size, tol_cm)?;
        self.model_face = Some(ChosenModelFace {
            document,
            feature,
            key: face_key,
        });
        self.model_edges.clear();
        self.selected_edge_outlines = None;
        self.create_features.fit_mesh_face.pick_seq = self
            .create_features
            .fit_mesh_face
            .pick_seq
            .saturating_add(1);
        self.create_features.fit_mesh_face.pick = Some(GuiFitMeshFacePick {
            document,
            generation,
            sequence: self.create_features.fit_mesh_face.pick_seq,
            target_body,
            facets,
        });
        Ok(Some(true))
    }
}
