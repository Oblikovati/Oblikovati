// SPDX-License-Identifier: GPL-2.0-only
//! Active Freeform overlay assembly and plane resolution helpers (#3918).
use super::{
    cylinder_mesh::build_freeform_cylinder_preview_triangles,
    mesh::build_freeform_box_preview_triangles, plane_mesh::build_freeform_plane_preview_triangles,
    quadball_mesh::build_freeform_quadball_preview_triangles,
    sphere_mesh::build_freeform_sphere_preview_triangles,
    thicken_mesh::build_freeform_thicken_plane_preview_triangles,
    torus_mesh::build_freeform_torus_preview_triangles,
};
use crate::owner::*;
use oblikovati_gui::GuiFreeformBoxRequest;
use oblikovati_model::{
    feature::{
        freeform::{FreeformBoxSpec, FreeformPrimitive, FreeformThickenDirection},
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneReference, WorkPlaneResolver},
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
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(Vec::new());
        };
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
        if def.is_finished() {
            return Ok(Vec::new());
        }
        let mut tris = Vec::new();
        for (idx, primitive) in def.primitives().iter().enumerate() {
            let thicken_op = def.thickens().iter().rev().find(|op| op.body_index == idx);
            match primitive {
                FreeformPrimitive::Box(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    tris.extend(build_freeform_box_preview_triangles(&plane, spec));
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
                    if let Some(op) = thicken_op {
                        let axis_dir = match op.direction {
                            FreeformThickenDirection::Normal => None,
                            FreeformThickenDirection::Axis(axis_ref) => {
                                Some(self.resolve_freeform_axis_ref(document, axis_ref)?)
                            }
                        };
                        tris.extend(build_freeform_thicken_plane_preview_triangles(
                            &plane,
                            spec,
                            axis_dir,
                            op.thickness_cm,
                            op.reverse,
                        ));
                    }
                }
            }
        }
        Ok(tris)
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
