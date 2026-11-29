// SPDX-License-Identifier: GPL-2.0-only
//! Active Freeform overlay assembly and plane resolution helpers (#3918).
use super::{
    cylinder_mesh::build_freeform_cylinder_preview_triangles,
    mesh::build_freeform_box_display_triangles, plane_mesh::build_freeform_plane_preview_triangles,
    quadball_mesh::build_freeform_quadball_preview_triangles,
    sphere_mesh::build_freeform_sphere_preview_triangles,
    torus_mesh::build_freeform_torus_preview_triangles,
};
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformBoxPick, GuiFreeformBoxPickTarget, GuiFreeformBoxRequest, GuiOriginPlaneKind,
};
use oblikovati_model::{
    feature::{
        freeform::{FreeformBoxSpec, FreeformPrimitive},
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference, WorkPlaneResolver},
    },
    sketch::SketchPlane,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn active_form_overlay_triangles(
        &self,
        document: u64,
    ) -> Result<Vec<oblikovati_viewport::ViewportTriangle>, String> {
        Ok(self.active_form_overlay_with_replace(document)?.0)
    }

    pub(super) fn active_form_overlay_with_replace(
        &self,
        document: u64,
    ) -> Result<(Vec<oblikovati_viewport::ViewportTriangle>, bool), String> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok((Vec::new(), false));
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok((Vec::new(), false));
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok((Vec::new(), false));
        };
        let smooth = !self.create_features.freeform.faceted_display;
        let translucent = self.create_features.freeform.translucent;
        let mut tris = self.active_form_distance_annotation_triangles(document, form_id);
        let has_creases = self.has_freeform_crease_overlay(document, form_id);
        let has_welds = self.has_freeform_weld_overlay(document, form_id);
        if def.is_finished() && smooth && !translucent && !has_creases && !has_welds {
            return Ok((tris, false));
        }
        if !def.is_finished() || !smooth || translucent || has_welds {
            for (prim_idx, primitive) in def.primitives().iter().enumerate() {
                match primitive {
                    FreeformPrimitive::Box(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        if has_welds {
                            tris.extend(self.build_freeform_box_with_welds(
                                (document, form_id, prim_idx),
                                &plane,
                                spec,
                                (smooth, translucent),
                            )?);
                        } else {
                            tris.extend(build_freeform_box_display_triangles(
                                &plane,
                                spec,
                                smooth,
                                translucent,
                            ));
                        }
                    }
                    FreeformPrimitive::Sphere(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        tris.extend(build_freeform_sphere_preview_triangles(&plane, spec));
                    }
                    FreeformPrimitive::Cylinder(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        tris.extend(build_freeform_cylinder_preview_triangles(&plane, spec));
                    }
                    FreeformPrimitive::Torus(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        tris.extend(build_freeform_torus_preview_triangles(&plane, spec));
                    }
                    FreeformPrimitive::Quadball(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        tris.extend(build_freeform_quadball_preview_triangles(&plane, spec));
                    }
                    FreeformPrimitive::Plane(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        tris.extend(build_freeform_plane_preview_triangles(&plane, spec));
                    }
                }
            }
        }
        self.append_freeform_crease_overlay(document, form_id, &mut tris)?;
        self.append_freeform_weld_overlay(document, form_id, &mut tris)?;
        Ok((tris, def.is_finished() && (translucent || has_welds)))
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

    pub(super) fn resolve_freeform_plane_ref(
        &self,
        document: u64,
        reference: &WorkPlaneReference,
    ) -> Result<SketchPlane, String> {
        match reference {
            WorkPlaneReference::Origin(origin) => Ok(origin.plane()),
            WorkPlaneReference::Feature(id) => {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                let eval = self.part_scenes.current(session)?;
                eval.plane(*id).map_err(|cause| cause.to_string())
            }
            WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_) => {
                Ok(SketchPlane::xy())
            }
        }
    }

    pub(super) fn active_document_id(&self) -> Result<u64, String> {
        self.files
            .workspace()
            .active_document()
            .ok_or_else(|| "freeform: expected an active document".into())
    }

    pub(super) fn part_background(&self) -> [f64; 3] {
        [0.14, 0.16, 0.19]
    }
}

pub(super) fn request_to_box_spec(req: &GuiFreeformBoxRequest) -> FreeformBoxSpec {
    FreeformBoxSpec {
        plane: req.plane.clone(),
        center_cm: req.center_cm,
        length_cm: req.length_cm,
        width_cm: req.width_cm,
        height_cm: req.height_cm,
        length_faces: req.length_faces,
        width_faces: req.width_faces,
        height_faces: req.height_faces,
        direction: req.direction,
        symmetry_length: req.symmetry_length,
        symmetry_width: req.symmetry_width,
        symmetry_height: req.symmetry_height,
    }
}
