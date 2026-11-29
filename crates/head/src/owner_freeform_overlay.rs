// SPDX-License-Identifier: GPL-2.0-only
//! Active Freeform overlay assembly and plane resolution helpers (#3918).
use super::{
    cylinder_mesh::build_freeform_cylinder_preview_triangles,
    flatten::build_freeform_box_triangles_with_overrides,
    make_uniform_mesh::build_freeform_box_knots_display_triangles,
    plane_mesh::build_freeform_plane_preview_triangles,
    quadball_mesh::build_freeform_quadball_preview_triangles,
    sphere_mesh::build_freeform_sphere_preview_triangles,
    subdivide_mesh::build_cage_display_triangles,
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
    pub(super) fn refresh_active_freeform_overlay(&mut self) -> Result<(), String> {
        let Some((document, _)) = self.create_features.freeform.active_form else {
            self.clear_extrusion_preview();
            return Ok(());
        };
        self.part_scenes.ensure_current(&mut self.files, document)?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let (triangles, replace_solid) = self.active_form_overlay_with_replace(document)?;
        if triangles.is_empty() {
            self.clear_extrusion_preview();
        } else {
            let scene = oblikovati_viewport::ViewportScene {
                background: self.part_background(),
                triangles,
            };
            let kind = if replace_solid {
                super::super::owner_extrusion_preview::PreviewKind::Replacement
            } else {
                super::super::owner_extrusion_preview::PreviewKind::Additive
            };
            self.extrusion_preview = Some((document, generation, scene, kind));
            self.part_scenes.invalidate_presentation();
        }
        Ok(())
    }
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
        tris.extend(self.active_form_inserted_edge_triangles(document, form_id));
        let has_creases = self.has_freeform_crease_overlay(document, form_id);
        let has_bridges = self.has_freeform_bridge_overlay(document, form_id);
        let has_match = self.has_freeform_match_edge_overlay();
        let has_welds = self.has_freeform_weld_overlay(document, form_id);
        let has_uniform = self.has_freeform_make_uniform_overlay(document, form_id);
        let has_align = self.has_freeform_align_overlay(document, form_id);
        let has_edit_form = self.has_freeform_edit_form_overlay();
        let has_mirrors = self.has_freeform_mirror_overlay(document, form_id);
        let flatten_active = self.create_features.freeform.flatten.active;
        let overrides = self
            .create_features
            .freeform
            .flatten
            .committed_overrides
            .get(&(document, form_id));
        let custom_cage = self
            .create_features
            .freeform
            .subdivide
            .cages
            .get(&(document, form_id));
        if def.is_finished()
            && smooth
            && !translucent
            && !has_creases
            && !has_bridges
            && !has_match
            && !has_welds
            && !has_uniform
            && !has_align
            && !has_edit_form
            && !has_mirrors
            && !flatten_active
            && overrides.is_none()
            && custom_cage.is_none()
        {
            return Ok((tris, false));
        }
        if !def.is_finished()
            || !smooth
            || translucent
            || has_welds
            || flatten_active
            || overrides.is_some()
            || custom_cage.is_some()
        {
            for (idx, primitive) in def.primitives().iter().enumerate() {
                let thicken_op = def.thickens().iter().rev().find(|op| op.body_index == idx);
                match primitive {
                    FreeformPrimitive::Box(spec) => {
                        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                        if has_welds {
                            tris.extend(self.build_freeform_box_with_welds(
                                (document, form_id, idx),
                                &plane,
                                spec,
                                (smooth, translucent),
                            )?);
                        } else if let Some(cage) = custom_cage {
                            tris.extend(build_cage_display_triangles(
                                &plane,
                                spec,
                                cage,
                                smooth,
                                translucent,
                                &[],
                            ));
                        } else if let Some(knots) = self.box_knots_for(document, form_id, idx) {
                            tris.extend(build_freeform_box_knots_display_triangles(
                                &plane,
                                spec,
                                knots,
                                smooth,
                                translucent,
                            ));
                        } else {
                            tris.extend(build_freeform_box_triangles_with_overrides(
                                &plane,
                                spec,
                                overrides,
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
                        let mut sheet = build_freeform_plane_preview_triangles(&plane, spec);
                        if matches!(
                            spec.plane,
                            WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_)
                        ) {
                            super::convert::lift_triangles(&mut sheet, plane.normal(), 0.008);
                        }
                        tris.extend(sheet);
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
        }
        self.append_freeform_crease_overlay(document, form_id, &mut tris)?;
        self.append_freeform_bridge_overlay(document, form_id, &mut tris)?;
        self.append_freeform_match_edge_overlay(&mut tris);
        self.append_freeform_weld_overlay(document, form_id, &mut tris)?;
        self.append_freeform_make_uniform_overlay(document, form_id, &mut tris)?;
        self.append_freeform_edit_form_overlay(document, form_id, &mut tris)?;
        self.append_freeform_mirror_overlay(document, form_id, &mut tris)?;
        tris.extend(self.freeform_flatten_overlay_triangles(document)?);
        let align_tx = self.effective_freeform_align_transform(document, form_id);
        align_tx.apply_triangles(&mut tris);
        self.append_freeform_align_overlay(document, form_id, &mut tris)?;
        Ok((
            tris,
            def.is_finished()
                && (translucent
                    || has_welds
                    || has_align
                    || overrides.is_some()
                    || custom_cage.is_some()),
        ))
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
            WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
                let workspace = self.files.workspace();
                let session = workspace
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                let guid = workspace
                    .identity(document)
                    .map_err(|cause| cause.to_string())?
                    .internal_name;
                let evaluation = self.part_scenes.current(session)?;
                for body in evaluation.ordered_bodies() {
                    if let Ok(plane) = body.face_plane(session.history(), guid, face.key()) {
                        return Ok(plane);
                    }
                }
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
