// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, body picking, and knot uniformization lifecycle for Freeform Make Uniform (#3918).
use super::make_uniform_mesh::{FreeformBoxKnots, pick_box_body, push_body_highlight_triangles};
use crate::owner::*;
use oblikovati_gui::{GuiFreeformMakeUniformAction, GuiFreeformMakeUniformState};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(in crate::owner) struct FreeformMakeUniformOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) selected_bodies: BTreeSet<usize>,
    pub(in crate::owner) knots_by_body: BTreeMap<(u64, FeatureId, usize), FreeformBoxKnots>,
    pub(in crate::owner) mesh_revision: u64,
}

impl FreeformMakeUniformOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.selected_bodies.clear();
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_freeform_make_uniform_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformMakeUniformState> {
        self.active_freeform_for(document)?;
        let state = &self.create_features.freeform.make_uniform;
        Some(GuiFreeformMakeUniformState {
            active: state.active,
            selected_body_count: state.selected_bodies.len(),
            mesh_revision: state.mesh_revision,
        })
    }

    pub(super) fn freeform_make_uniform_command(
        &mut self,
        action: GuiFreeformMakeUniformAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformMakeUniformAction::Begin => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                let state = &mut self.create_features.freeform.make_uniform;
                state.clear_draft();
                state.active = true;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformMakeUniformAction::Commit => self.commit_freeform_make_uniform(),
            GuiFreeformMakeUniformAction::Cancel => {
                let was_active = self.create_features.freeform.make_uniform.active
                    || !self
                        .create_features
                        .freeform
                        .make_uniform
                        .selected_bodies
                        .is_empty();
                self.create_features.freeform.make_uniform.clear_draft();
                if was_active {
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(was_active)
            }
        }
    }

    fn commit_freeform_make_uniform(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        let selected: Vec<usize> = self
            .create_features
            .freeform
            .make_uniform
            .selected_bodies
            .iter()
            .copied()
            .collect();
        if selected.is_empty() {
            return Ok(false);
        }
        for prim_idx in selected {
            if let Some(knots) = self
                .create_features
                .freeform
                .make_uniform
                .knots_by_body
                .get_mut(&(document, form_id, prim_idx))
            {
                knots.make_uniform();
            }
        }
        let state = &mut self.create_features.freeform.make_uniform;
        state.mesh_revision = state.mesh_revision.saturating_add(1);
        state.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    /// Insert a nonuniform edge loop at normalized `location` on the first Box body of the active form.
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn insert_freeform_edge_at_location(&mut self, location: f64) -> Result<(), String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Err("insert_freeform_edge_at_location: expected an active freeform".into());
        };
        let box_spec = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let feature = session
                .snapshot()
                .work_geometry
                .get(form_id)
                .map_err(|cause| cause.to_string())?;
            let PartFeatureDefinition::Freeform(def) = feature.definition() else {
                return Err("insert_freeform_edge_at_location: expected Freeform feature".into());
            };
            def.primitives().iter().enumerate().find_map(|(idx, p)| {
                if let FreeformPrimitive::Box(spec) = p {
                    Some((idx, spec.clone()))
                } else {
                    None
                }
            })
        };
        let Some((prim_idx, spec)) = box_spec else {
            return Err("insert_freeform_edge_at_location: expected a Freeform Box body".into());
        };
        let state = &mut self.create_features.freeform.make_uniform;
        let knots = state
            .knots_by_body
            .entry((document, form_id, prim_idx))
            .or_insert_with(|| FreeformBoxKnots::uniform_from_spec(&spec));
        knots.insert_edge_location(location);
        state.mesh_revision = state.mesh_revision.saturating_add(1);
        self.refresh_active_freeform_overlay()?;
        Ok(())
    }

    pub(in crate::owner) fn pick_freeform_make_uniform_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.make_uniform.active {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let primitives = self.active_freeform_box_specs(document, form_id)?;
        let hit = primitives
            .iter()
            .find(|(_, plane, spec)| pick_box_body(line, plane, spec))
            .map(|(idx, _, _)| *idx);
        let Some(prim_idx) = hit else {
            return Ok(Some(false));
        };
        self.create_features
            .freeform
            .make_uniform
            .selected_bodies
            .insert(prim_idx);
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    pub(super) fn box_knots_for(
        &self,
        document: u64,
        form_id: FeatureId,
        prim_idx: usize,
    ) -> Option<&FreeformBoxKnots> {
        self.create_features
            .freeform
            .make_uniform
            .knots_by_body
            .get(&(document, form_id, prim_idx))
    }

    pub(super) fn has_freeform_make_uniform_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> bool {
        let state = &self.create_features.freeform.make_uniform;
        !state.selected_bodies.is_empty()
            || state
                .knots_by_body
                .keys()
                .any(|&(doc, fid, _)| doc == document && fid == form_id)
    }

    pub(super) fn append_freeform_make_uniform_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        let selected = &self.create_features.freeform.make_uniform.selected_bodies;
        if selected.is_empty() {
            return Ok(());
        }
        for (prim_idx, plane, spec) in self.active_freeform_box_specs(document, form_id)? {
            if !selected.contains(&prim_idx) {
                continue;
            }
            let knots = self
                .box_knots_for(document, form_id, prim_idx)
                .cloned()
                .unwrap_or_else(|| FreeformBoxKnots::uniform_from_spec(&spec));
            push_body_highlight_triangles(out, &plane, &spec, &knots);
        }
        Ok(())
    }

    fn active_freeform_box_specs(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<
        Vec<(
            usize,
            oblikovati_model::sketch::SketchPlane,
            oblikovati_model::feature::freeform::FreeformBoxSpec,
        )>,
        String,
    > {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(Vec::new());
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for (idx, primitive) in def.primitives().iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                out.push((idx, plane, spec.clone()));
            }
        }
        Ok(out)
    }
}
