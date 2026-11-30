// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, face picking, and 3D manipulator overlay for Freeform Edit Form (#3918).
use super::{
    bridge_mesh::{
        FreeformFaceId, FreeformQuadFace, extract_box_control_faces, pick_nearest_face,
        push_face_highlight,
    },
    edit_form_mesh::{
        EDIT_FORM_FACE_HIGHLIGHT_COLOR, face_local_axes, push_edit_form_manipulator,
        view_axes_from_ray, world_axes,
    },
};
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformEditFormAction, GuiFreeformEditFormFilter, GuiFreeformEditFormSpace,
    GuiFreeformEditFormState, GuiFreeformEditFormTransformMode,
};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeSet;

const MANIPULATOR_SCALE_CM: f64 = 1.8;

pub(in crate::owner) struct FreeformEditFormOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) filter: GuiFreeformEditFormFilter,
    pub(in crate::owner) transform_mode: GuiFreeformEditFormTransformMode,
    pub(in crate::owner) space: GuiFreeformEditFormSpace,
    pub(in crate::owner) selected_faces: BTreeSet<FreeformFaceId>,
    pub(in crate::owner) anchor_cm: Option<[f64; 3]>,
    pub(in crate::owner) local_axes: [[f64; 3]; 3],
    pub(in crate::owner) view_axes: [[f64; 3]; 3],
    pub(in crate::owner) deformed: bool,
}

impl Default for FreeformEditFormOwnerState {
    fn default() -> Self {
        Self {
            active: false,
            filter: GuiFreeformEditFormFilter::All,
            transform_mode: GuiFreeformEditFormTransformMode::All,
            space: GuiFreeformEditFormSpace::World,
            selected_faces: BTreeSet::new(),
            anchor_cm: None,
            local_axes: world_axes(),
            view_axes: world_axes(),
            deformed: false,
        }
    }
}

impl FreeformEditFormOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.filter = GuiFreeformEditFormFilter::All;
        self.transform_mode = GuiFreeformEditFormTransformMode::All;
        self.space = GuiFreeformEditFormSpace::World;
        self.selected_faces.clear();
        self.anchor_cm = None;
        self.local_axes = world_axes();
        self.view_axes = world_axes();
        self.deformed = false;
    }

    pub(super) fn active_axes(&self) -> [[f64; 3]; 3] {
        match self.space {
            GuiFreeformEditFormSpace::World => world_axes(),
            GuiFreeformEditFormSpace::View => self.view_axes,
            GuiFreeformEditFormSpace::Local => self.local_axes,
        }
    }

    pub(super) fn manipulator_visible(&self) -> bool {
        self.active && !self.selected_faces.is_empty() && self.anchor_cm.is_some()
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
    pub(in crate::owner) fn gui_freeform_edit_form_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformEditFormState> {
        let _form_id = self.active_freeform_for(document)?;
        let state = &self.create_features.freeform.edit_form;
        Some(GuiFreeformEditFormState {
            active: state.active,
            filter: state.filter,
            transform_mode: state.transform_mode,
            space: state.space,
            selected_entity_count: state.selected_faces.len(),
            manipulator_visible: state.manipulator_visible(),
            manipulator_origin_cm: state.anchor_cm,
            manipulator_axes: state.active_axes(),
            deformed: state.deformed,
        })
    }

    pub(super) fn open_freeform_edit_form(&mut self) -> Result<bool, String> {
        if self.create_features.freeform.active_form.is_none() {
            return Ok(false);
        }
        let state = &mut self.create_features.freeform.edit_form;
        state.clear_draft();
        state.active = true;
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn close_freeform_edit_form(&mut self) -> Result<bool, String> {
        let was_active = self.create_features.freeform.edit_form.active;
        self.create_features.freeform.edit_form.clear_draft();
        if was_active {
            self.refresh_active_freeform_overlay()?;
        }
        Ok(was_active)
    }

    pub(super) fn freeform_edit_form_command(
        &mut self,
        action: GuiFreeformEditFormAction,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.edit_form.active {
            return Ok(false);
        }
        match action {
            GuiFreeformEditFormAction::SetFilter(filter) => {
                self.create_features.freeform.edit_form.filter = filter;
                Ok(false)
            }
            GuiFreeformEditFormAction::SetTransformMode(mode) => {
                self.create_features.freeform.edit_form.transform_mode = mode;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformEditFormAction::SetSpace(space) => {
                self.create_features.freeform.edit_form.space = space;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformEditFormAction::Commit => {
                self.create_features.freeform.edit_form.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_edit_form_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.edit_form.active {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let faces = self.edit_form_control_faces(document, form_id)?;
        let Some(picked_id) = pick_nearest_face(line, &faces) else {
            return Ok(Some(false));
        };
        let Some(face) = faces.iter().find(|f| f.id == picked_id) else {
            return Ok(Some(false));
        };
        let state = &mut self.create_features.freeform.edit_form;
        state.selected_faces.clear();
        state.selected_faces.insert(picked_id);
        state.anchor_cm = Some(face.center);
        state.local_axes = face_local_axes(face);
        state.view_axes = view_axes_from_ray(line);
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    pub(super) fn has_freeform_edit_form_overlay(&self) -> bool {
        self.create_features
            .freeform
            .edit_form
            .manipulator_visible()
    }

    pub(super) fn append_freeform_edit_form_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        let state = &self.create_features.freeform.edit_form;
        if !state.manipulator_visible() {
            return Ok(());
        }
        let faces = self.edit_form_control_faces(document, form_id)?;
        for face in &faces {
            if state.selected_faces.contains(&face.id) {
                push_face_highlight(out, face, EDIT_FORM_FACE_HIGHLIGHT_COLOR);
            }
        }
        if let Some(origin) = state.anchor_cm {
            push_edit_form_manipulator(
                out,
                origin,
                state.active_axes(),
                state.transform_mode,
                MANIPULATOR_SCALE_CM,
            );
        }
        Ok(())
    }

    fn edit_form_control_faces(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<Vec<FreeformQuadFace>, String> {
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
        let mut all_faces = Vec::new();
        for (prim_idx, primitive) in def.primitives().iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                all_faces.extend(extract_box_control_faces(prim_idx, &plane, spec));
            }
        }
        Ok(all_faces)
    }
}
