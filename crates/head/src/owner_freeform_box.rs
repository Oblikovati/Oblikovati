// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Box picking, preview, commit, and Finish Freeform helpers (#3918).
use super::{
    FreeformBoxPreview,
    mesh::{build_freeform_box_display_triangles, intersect_ray_with_plane},
    overlay::request_to_box_spec,
};
use crate::owner::*;
use oblikovati_automation::{append_freeform_primitive, prepare_freeform_box, replace_freeform};
use oblikovati_gui::{
    GuiFreeformBoxPick, GuiFreeformBoxPickTarget, GuiFreeformBoxRequest, GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    freeform::FreeformPrimitive,
    part::PartFeatureDefinition,
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use oblikovati_viewport::ViewportScene;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn pick_freeform_box_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.box_active {
            return Ok(None);
        }
        let Some(plane_ref) = self.create_features.freeform.picked_plane.clone() else {
            return Ok(Some(false));
        };
        let plane = self.resolve_freeform_plane_ref(document, &plane_ref)?;
        let Some(center_cm) = intersect_ray_with_plane(line, &plane) else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.create_features.freeform.pick_seq += 1;
        self.create_features.freeform.pick = Some(GuiFreeformBoxPick {
            document,
            generation,
            sequence: self.create_features.freeform.pick_seq,
            plane: None,
            center_cm: Some(center_cm),
        });
        Ok(Some(true))
    }

    pub(super) fn pick_freeform_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.box_active {
            return Ok(false);
        }
        let document = self.active_document_id()?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        let plane_ref = WorkPlaneReference::Origin(origin);
        self.create_features.freeform.picked_plane = Some(plane_ref.clone());
        self.create_features.freeform.pick_target = GuiFreeformBoxPickTarget::Center;
        self.create_features.freeform.pick_seq += 1;
        self.create_features.freeform.pick = Some(GuiFreeformBoxPick {
            document,
            generation,
            sequence: self.create_features.freeform.pick_seq,
            plane: Some((plane_ref, kind.label().to_string())),
            center_cm: None,
        });
        Ok(true)
    }

    pub(super) fn preview_freeform_box(
        &mut self,
        request: &GuiFreeformBoxRequest,
    ) -> Result<bool, String> {
        let spec = request_to_box_spec(request);
        let result = spec.validate().and_then(|()| {
            let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
            let mut triangles = self.active_form_overlay_triangles(request.document)?;
            let smooth = !self.create_features.freeform.faceted_display;
            let translucent = self.create_features.freeform.translucent;
            triangles.extend(build_freeform_box_display_triangles(
                &plane,
                &spec,
                smooth,
                translucent,
            ));
            let scene = ViewportScene {
                background: self.part_background(),
                triangles,
            };
            let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
            self.extrusion_preview = Some((request.document, request.generation, scene, kind));
            self.part_scenes.invalidate_presentation();
            Ok(())
        });
        if result.is_err() {
            self.clear_extrusion_preview();
        }
        self.create_features.freeform.preview = Some(FreeformBoxPreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    pub(super) fn commit_freeform_box(
        &mut self,
        request: &GuiFreeformBoxRequest,
    ) -> Result<bool, String> {
        let spec = request_to_box_spec(request);
        spec.validate()?;
        let document = request.document;
        let active_form = self.active_freeform_for(document);
        let form_id = match active_form {
            None => {
                let prepared = {
                    let session = self
                        .files
                        .workspace()
                        .session(document)
                        .map_err(|cause| cause.to_string())?;
                    prepare_freeform_box(session.snapshot(), spec, false)
                        .map_err(|cause| cause.to_string())?
                };
                let label = format!("Create {}", prepared.name());
                let (id, _) = oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    &label,
                    |snapshot, ids| prepared.clone().create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
                self.create_features.freeform.active_form = Some((document, id));
                self.create_features.freeform.faceted_display = false;
                id
            }
            Some(existing_id) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Add Freeform Box",
                    |snapshot, _| {
                        append_freeform_primitive(
                            snapshot,
                            existing_id,
                            FreeformPrimitive::Box(spec.clone()),
                        )
                        .map(|_| ())
                    },
                )
                .map_err(|cause| cause.to_string())?;
                existing_id
            }
        };
        self.create_features.freeform.clear_all_drafts();
        self.create_features.freeform.active_form = Some((document, form_id));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn finish_active_freeform(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form.take() else {
            return Ok(false);
        };
        self.create_features.freeform.faceted_display = false;
        self.create_features.freeform.translucent = false;
        self.create_features.freeform.select_through.0 = true;
        self.create_features.freeform.clear_all_drafts();
        let needs_finish = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .work_geometry
                .get(form_id)
                .ok()
                .and_then(|f| match f.definition() {
                    PartFeatureDefinition::Freeform(def) if !def.is_finished() => {
                        Some(def.with_finished(true))
                    }
                    _ => None,
                })
        };
        if let Some(finished_def) = needs_finish {
            oblikovati_automation::edit_part_with_checkpoints(
                &mut self.files,
                &mut self.part_scenes,
                document,
                "Finish Freeform",
                |snapshot, _| replace_freeform(snapshot, form_id, finished_def.clone()),
            )
            .map_err(|cause| cause.to_string())?;
        }
        self.clear_extrusion_preview();
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
