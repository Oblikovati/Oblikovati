// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, live blue preview, and commit for Part Freeform Thicken (#3918).
use super::super::*;
use super::thicken_mesh::{build_freeform_thicken_plane_preview_triangles, ray_hits_plane_body};
use oblikovati_automation::append_freeform_thicken;
use oblikovati_gui::{
    GuiFreeformThickenAction, GuiFreeformThickenPick, GuiFreeformThickenPickTarget,
    GuiFreeformThickenPreview, GuiFreeformThickenPreviewState, GuiFreeformThickenRequest,
};
use oblikovati_model::feature::{
    freeform::{FreeformPrimitive, FreeformThickenDirection, FreeformThickenOp},
    part::PartFeatureDefinition,
    work_axis::WorkAxisReference,
    work_plane::WorkPlaneResolver,
};
use oblikovati_viewport::ViewportScene;

pub(in crate::owner) struct FreeformThickenPreview {
    pub(super) request: GuiFreeformThickenRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformThickenOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiFreeformThickenPickTarget,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformThickenPick>,
    pub(in crate::owner) preview: Option<FreeformThickenPreview>,
}

impl FreeformThickenOwnerState {
    pub(super) fn clear(&mut self) {
        self.active = false;
        self.pick_target = GuiFreeformThickenPickTarget::Body;
        self.preview = None;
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
    pub(in crate::owner) fn gui_freeform_thicken_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformThickenPreviewState> {
        let preview = self.create_features.freeform.thicken.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformThickenPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformThickenPreview::Ready,
                    Err(cause) => GuiFreeformThickenPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_thicken_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformThickenPick> {
        self.create_features
            .freeform
            .thicken
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_thicken_command(
        &mut self,
        action: GuiFreeformThickenAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformThickenAction::Open => {
                let state = &mut self.create_features.freeform.thicken;
                state.active = true;
                state.pick_target = GuiFreeformThickenPickTarget::Body;
                state.preview = None;
                Ok(false)
            }
            GuiFreeformThickenAction::SetPickTarget(target) => {
                self.create_features.freeform.thicken.pick_target = target;
                Ok(false)
            }
            GuiFreeformThickenAction::PickOriginAxis(axis_ref) => {
                self.pick_freeform_thicken_origin_axis(axis_ref)
            }
            GuiFreeformThickenAction::Preview(request) => self.preview_freeform_thicken(&request),
            GuiFreeformThickenAction::ClearPreview => {
                self.create_features.freeform.thicken.preview = None;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformThickenAction::Commit(request) => self.commit_freeform_thicken(&request),
            GuiFreeformThickenAction::Clear => {
                self.create_features.freeform.thicken.clear();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_thicken_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.thicken.active {
            return Ok(None);
        }
        if self.create_features.freeform.thicken.pick_target != GuiFreeformThickenPickTarget::Body {
            return Ok(Some(false));
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(Some(false));
        };
        let (generation, primitives) = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
                return Ok(Some(false));
            };
            let PartFeatureDefinition::Freeform(def) = feature.definition() else {
                return Ok(Some(false));
            };
            (session.generation(), def.primitives().to_vec())
        };
        let mut hit_index = None;
        for (idx, primitive) in primitives.iter().enumerate() {
            if let FreeformPrimitive::Plane(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                if ray_hits_plane_body(line, &plane, spec) {
                    hit_index = Some(idx);
                    break;
                }
            }
        }
        let Some(body_index) = hit_index else {
            return Ok(Some(false));
        };
        let state = &mut self.create_features.freeform.thicken;
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformThickenPick {
            document,
            generation,
            sequence: state.pick_seq,
            body: Some((body_index, "1 Body".to_string())),
            axis: None,
        });
        Ok(Some(true))
    }

    fn pick_freeform_thicken_origin_axis(
        &mut self,
        axis_ref: WorkAxisReference,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.thicken.active {
            return Ok(false);
        }
        let document = self.active_document_id()?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let label = match axis_ref {
            WorkAxisReference::OriginX => "X Axis",
            WorkAxisReference::OriginY => "Y Axis",
            WorkAxisReference::OriginZ => "Z Axis",
            WorkAxisReference::Feature(_) => "Work Axis",
        };
        let state = &mut self.create_features.freeform.thicken;
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformThickenPick {
            document,
            generation,
            sequence: state.pick_seq,
            body: None,
            axis: Some((axis_ref, label.to_string())),
        });
        Ok(true)
    }

    pub(super) fn resolve_freeform_axis_ref(
        &self,
        document: u64,
        reference: WorkAxisReference,
    ) -> Result<[f64; 3], String> {
        match reference {
            WorkAxisReference::OriginX => Ok([1.0, 0.0, 0.0]),
            WorkAxisReference::OriginY => Ok([0.0, 1.0, 0.0]),
            WorkAxisReference::OriginZ => Ok([0.0, 0.0, 1.0]),
            WorkAxisReference::Feature(id) => {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                let eval = self.part_scenes.current(session)?;
                eval.axis(id)
                    .map(|line| line.direction())
                    .map_err(|cause| cause.to_string())
            }
        }
    }

    fn preview_freeform_thicken(
        &mut self,
        request: &GuiFreeformThickenRequest,
    ) -> Result<bool, String> {
        let op = request_to_thicken_op(request);
        let result = self.build_thicken_preview_scene(request, &op).map(|scene| {
            let kind = super::super::super::owner_extrusion_preview::PreviewKind::Additive;
            self.extrusion_preview = Some((request.document, request.generation, scene, kind));
            self.part_scenes.invalidate_presentation();
        });
        if result.is_err() {
            self.refresh_active_freeform_overlay()?;
        }
        self.create_features.freeform.thicken.preview = Some(FreeformThickenPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn build_thicken_preview_scene(
        &self,
        request: &GuiFreeformThickenRequest,
        op: &FreeformThickenOp,
    ) -> Result<ViewportScene, String> {
        let primitives = {
            let session = self
                .files
                .workspace()
                .session(request.document)
                .map_err(|cause| cause.to_string())?;
            let feature = session
                .snapshot()
                .work_geometry
                .get(request.form_id)
                .map_err(|cause| cause.to_string())?;
            let PartFeatureDefinition::Freeform(def) = feature.definition() else {
                return Err("freeform thicken: expected a Freeform feature".into());
            };
            def.primitives().to_vec()
        };
        op.validate(primitives.len())?;
        let axis_dir = match op.direction {
            FreeformThickenDirection::Normal => None,
            FreeformThickenDirection::Axis(axis_ref) => {
                Some(self.resolve_freeform_axis_ref(request.document, axis_ref)?)
            }
        };
        let mut triangles = self.active_form_overlay_triangles(request.document)?;
        if let Some(FreeformPrimitive::Plane(spec)) = primitives.get(op.body_index) {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            triangles.extend(build_freeform_thicken_plane_preview_triangles(
                &plane,
                spec,
                axis_dir,
                op.thickness_cm,
                op.reverse,
            ));
        }
        Ok(ViewportScene {
            background: self.part_background(),
            triangles,
        })
    }

    fn commit_freeform_thicken(
        &mut self,
        request: &GuiFreeformThickenRequest,
    ) -> Result<bool, String> {
        let op = request_to_thicken_op(request);
        let document = request.document;
        let form_id = request.form_id;
        oblikovati_automation::edit_part_with_checkpoints(
            &mut self.files,
            &mut self.part_scenes,
            document,
            "Freeform Thicken",
            |snapshot, _| append_freeform_thicken(snapshot, form_id, op.clone()).map(|_| ()),
        )
        .map_err(|cause| cause.to_string())?;
        self.create_features.freeform.thicken.clear();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }
}

fn request_to_thicken_op(req: &GuiFreeformThickenRequest) -> FreeformThickenOp {
    FreeformThickenOp {
        body_index: req.body_index,
        thicken_type: req.thicken_type,
        thickness_cm: req.thickness_cm,
        direction: req.direction,
        reverse: req.reverse,
    }
}
