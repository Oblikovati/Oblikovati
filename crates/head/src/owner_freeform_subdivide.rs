// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, viewport face picking, preview, and commit for Freeform Subdivide (#3918).
use super::subdivide_mesh::{
    FreeformControlCage, build_cage_display_triangles, pick_cage_face, subdivide_control_cage,
};
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformSubdivideAction, GuiFreeformSubdividePick, GuiFreeformSubdividePreview,
    GuiFreeformSubdividePreviewState, GuiFreeformSubdivideRequest,
};
use oblikovati_model::feature::{
    FeatureId,
    freeform::{FreeformBoxSpec, FreeformPrimitive},
    part::PartFeatureDefinition,
};
use oblikovati_viewport::ViewportScene;
use std::collections::BTreeMap;

pub(in crate::owner) struct FreeformSubdividePreview {
    pub(super) request: GuiFreeformSubdivideRequest,
    pub(super) result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformSubdivideOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformSubdividePick>,
    pub(in crate::owner) preview: Option<FreeformSubdividePreview>,
    /// Committed subdivided control cages per `(document, form_id)` during Freeform editing.
    pub(in crate::owner) cages: BTreeMap<(u64, FeatureId), FreeformControlCage>,
}

impl FreeformSubdivideOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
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
    pub(in crate::owner) fn gui_freeform_subdivide_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformSubdividePreviewState> {
        let preview = self.create_features.freeform.subdivide.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformSubdividePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiFreeformSubdividePreview::Ready,
                    Err(cause) => GuiFreeformSubdividePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_subdivide_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformSubdividePick> {
        self.create_features
            .freeform
            .subdivide
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn freeform_subdivide_command(
        &mut self,
        action: GuiFreeformSubdivideAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformSubdivideAction::Open => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                self.create_features.freeform.subdivide.active = true;
                self.create_features.freeform.subdivide.preview = None;
                Ok(false)
            }
            GuiFreeformSubdivideAction::Preview(request) => {
                self.preview_freeform_subdivide(&request)
            }
            GuiFreeformSubdivideAction::Commit(request) => self.commit_freeform_subdivide(&request),
            GuiFreeformSubdivideAction::Clear => {
                self.create_features.freeform.subdivide.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_subdivide_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.subdivide.active {
            return Ok(None);
        }
        let Some((form_id, spec)) = self.active_freeform_box_spec(document)? else {
            return Ok(Some(false));
        };
        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
        let cage = self.current_freeform_cage(document, form_id, &spec);
        let Some(face_index) = pick_cage_face(line, &plane, spec.center_cm, &cage) else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let sub = &mut self.create_features.freeform.subdivide;
        sub.pick_seq += 1;
        sub.pick = Some(GuiFreeformSubdividePick {
            document,
            generation,
            sequence: sub.pick_seq,
            face_index,
        });
        Ok(Some(true))
    }

    fn preview_freeform_subdivide(
        &mut self,
        request: &GuiFreeformSubdivideRequest,
    ) -> Result<bool, String> {
        let result = self.build_subdivide_preview_scene(request);
        match &result {
            Ok((scene, replace)) => {
                let kind = if *replace {
                    super::super::owner_extrusion_preview::PreviewKind::Replacement
                } else {
                    super::super::owner_extrusion_preview::PreviewKind::Additive
                };
                self.extrusion_preview =
                    Some((request.document, request.generation, scene.clone(), kind));
                self.part_scenes.invalidate_presentation();
            }
            Err(_) => {
                self.refresh_active_freeform_overlay()?;
            }
        }
        self.create_features.freeform.subdivide.preview = Some(FreeformSubdividePreview {
            request: request.clone(),
            result: result.map(|_| ()),
        });
        Ok(false)
    }

    fn commit_freeform_subdivide(
        &mut self,
        request: &GuiFreeformSubdivideRequest,
    ) -> Result<bool, String> {
        let Some((form_id, spec)) = self.active_freeform_box_spec(request.document)? else {
            return Err("freeform subdivide: expected an active freeform box".into());
        };
        let base = self.current_freeform_cage(request.document, form_id, &spec);
        let (next_cage, _) = subdivide_control_cage(
            &base,
            &request.faces,
            request.width,
            request.length,
            request.mode,
        );
        self.create_features
            .freeform
            .subdivide
            .cages
            .insert((request.document, form_id), next_cage);
        self.create_features.freeform.subdivide.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    fn build_subdivide_preview_scene(
        &self,
        request: &GuiFreeformSubdivideRequest,
    ) -> Result<(ViewportScene, bool), String> {
        if request.faces.is_empty() {
            return Err("freeform subdivide: expected at least one selected face".into());
        }
        let Some((form_id, spec)) = self.active_freeform_box_spec(request.document)? else {
            return Err("freeform subdivide: expected an active freeform box".into());
        };
        let plane = self.resolve_freeform_plane_ref(request.document, &spec.plane)?;
        let base = self.current_freeform_cage(request.document, form_id, &spec);
        let (preview_cage, highlight) = subdivide_control_cage(
            &base,
            &request.faces,
            request.width,
            request.length,
            request.mode,
        );
        let smooth = !self.create_features.freeform.faceted_display;
        let translucent = self.create_features.freeform.translucent;
        let triangles = build_cage_display_triangles(
            &plane,
            &spec,
            &preview_cage,
            smooth,
            translucent,
            &highlight,
        );
        let replace = self.is_active_form_finished(request.document, form_id)?;
        Ok((
            ViewportScene {
                background: self.part_background(),
                triangles,
            },
            replace,
        ))
    }

    pub(super) fn current_freeform_cage(
        &self,
        document: u64,
        form_id: FeatureId,
        spec: &FreeformBoxSpec,
    ) -> FreeformControlCage {
        self.create_features
            .freeform
            .subdivide
            .cages
            .get(&(document, form_id))
            .cloned()
            .unwrap_or_else(|| FreeformControlCage::from_box(spec))
    }

    fn active_freeform_box_spec(
        &self,
        document: u64,
    ) -> Result<Option<(FeatureId, FreeformBoxSpec)>, String> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(None);
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(None);
        };
        let box_spec = def.primitives().iter().find_map(|p| match p {
            FreeformPrimitive::Box(spec) => Some(spec.clone()),
            _ => None,
        });
        Ok(box_spec.map(|spec| (form_id, spec)))
    }

    fn is_active_form_finished(&self, document: u64, form_id: FeatureId) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        Ok(session
            .snapshot()
            .work_geometry
            .get(form_id)
            .ok()
            .is_some_and(
                |f| matches!(f.definition(), PartFeatureDefinition::Freeform(d) if d.is_finished()),
            ))
    }
}
