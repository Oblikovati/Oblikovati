// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, vertex picking, preview, and commit for Freeform Flatten (#3918).
use super::flatten_math::{
    build_flatten_preview_triangles, fit_plane_normal, pick_nearest_vertex,
    project_points_onto_plane, world_to_local,
};
use super::mesh::{
    FREEFORM_PURPLE, FREEFORM_PURPLE_TRANSLUCENT, SUBDIVISION_LINE_COLOR,
    TRANSLUCENT_MESH_LINE_COLOR, build_box_control_cage, catmull_clark_step, local_to_world,
    push_quad_triangles, push_subdivision_grid_lines, push_symmetry_planes,
};
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformFlattenAction, GuiFreeformFlattenMode, GuiFreeformFlattenPickTarget,
    GuiFreeformFlattenState, GuiOriginPlaneKind, MIN_FLATTEN_VERTICES,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        freeform::{FreeformBoxSpec, FreeformPrimitive},
        part::PartFeatureDefinition,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    },
    sketch::SketchPlane,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;

struct ActiveBoxVertices {
    plane: SketchPlane,
    spec: FreeformBoxSpec,
    world_verts: Vec<[f64; 3]>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformFlattenOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) mode: GuiFreeformFlattenMode,
    pub(in crate::owner) pick_target: GuiFreeformFlattenPickTarget,
    pub(in crate::owner) selected_vertices: Vec<usize>,
    pub(in crate::owner) plane: Option<(WorkPlaneReference, String)>,
    pub(in crate::owner) committed_overrides: BTreeMap<(u64, FeatureId), BTreeMap<usize, [f64; 3]>>,
}

impl FreeformFlattenOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.mode = GuiFreeformFlattenMode::AutoFit;
        self.pick_target = GuiFreeformFlattenPickTarget::Vertices;
        self.selected_vertices.clear();
        self.plane = None;
    }

    pub(super) fn preview_ready(&self) -> bool {
        self.selected_vertices.len() >= MIN_FLATTEN_VERTICES
            && (self.mode == GuiFreeformFlattenMode::AutoFit || self.plane.is_some())
    }
}

/// Build display triangles for a Freeform Box with optional committed vertex overrides.
pub(super) fn build_freeform_box_triangles_with_overrides(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    overrides: Option<&BTreeMap<usize, [f64; 3]>>,
    smooth: bool,
    translucent: bool,
) -> Vec<ViewportTriangle> {
    let (mut cage_verts, cage_quads) = build_box_control_cage(spec);
    if let Some(map) = overrides {
        for (&idx, &pos) in map {
            if let Some(slot) = cage_verts.get_mut(idx) {
                *slot = pos;
            }
        }
    }
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let surface_color = if translucent {
        FREEFORM_PURPLE_TRANSLUCENT
    } else {
        FREEFORM_PURPLE
    };
    if !smooth {
        let world_verts: Vec<[f64; 3]> = cage_verts.iter().copied().map(to_world).collect();
        let mut tris = Vec::with_capacity(cage_quads.len() * 6 + 12);
        for quad in &cage_quads {
            push_quad_triangles(&mut tris, &world_verts, *quad, surface_color);
        }
        push_subdivision_grid_lines(
            &mut tris,
            &cage_verts,
            &cage_quads,
            0.025,
            SUBDIVISION_LINE_COLOR,
            to_world,
        );
        push_symmetry_planes(&mut tris, spec, to_world);
        return tris;
    }
    let (v1, q1) = catmull_clark_step(&cage_verts, &cage_quads);
    let (v2, q2) = catmull_clark_step(&v1, &q1);
    let world_verts: Vec<[f64; 3]> = v2.iter().copied().map(to_world).collect();
    let mut tris = Vec::with_capacity(q2.len() * 2 + cage_quads.len() * 16 + 12);
    for quad in &q2 {
        push_quad_triangles(&mut tris, &world_verts, *quad, surface_color);
    }
    push_subdivision_grid_lines(&mut tris, &v1, &q1, 0.025, SUBDIVISION_LINE_COLOR, to_world);
    if translucent {
        push_subdivision_grid_lines(
            &mut tris,
            &v2,
            &q2,
            0.015,
            TRANSLUCENT_MESH_LINE_COLOR,
            to_world,
        );
    }
    push_symmetry_planes(&mut tris, spec, to_world);
    tris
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
    pub(in crate::owner) fn gui_freeform_flatten_state(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformFlattenState> {
        let flatten = &self.create_features.freeform.flatten;
        if !flatten.active || self.active_freeform_for(document).is_none() {
            return None;
        }
        Some(GuiFreeformFlattenState {
            document,
            generation,
            active: flatten.active,
            mode: flatten.mode,
            pick_target: flatten.pick_target,
            selected_vertices: flatten.selected_vertices.clone(),
            plane: flatten.plane.clone(),
            preview_ready: flatten.preview_ready(),
        })
    }

    pub(in crate::owner) fn freeform_flatten_command(
        &mut self,
        action: GuiFreeformFlattenAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformFlattenAction::Open => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                self.create_features.freeform.flatten.clear_draft();
                self.create_features.freeform.flatten.active = true;
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformFlattenAction::SetMode(mode) => {
                let flatten = &mut self.create_features.freeform.flatten;
                if !flatten.active {
                    return Ok(false);
                }
                flatten.mode = mode;
                flatten.pick_target = match mode {
                    GuiFreeformFlattenMode::AutoFit => GuiFreeformFlattenPickTarget::Vertices,
                    GuiFreeformFlattenMode::ParallelPlane => GuiFreeformFlattenPickTarget::Plane,
                };
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformFlattenAction::SetPickTarget(target) => {
                let flatten = &mut self.create_features.freeform.flatten;
                if flatten.active {
                    flatten.pick_target = target;
                }
                Ok(false)
            }
            GuiFreeformFlattenAction::PickOriginPlane(kind) => {
                self.pick_freeform_flatten_origin_plane(kind)
            }
            GuiFreeformFlattenAction::Commit => self.commit_freeform_flatten(),
            GuiFreeformFlattenAction::Clear => {
                self.create_features.freeform.flatten.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    fn pick_freeform_flatten_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.flatten.active {
            return Ok(false);
        }
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        self.create_features.freeform.flatten.plane =
            Some((WorkPlaneReference::Origin(origin), kind.label().to_string()));
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_freeform_flatten_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.flatten.active {
            return Ok(None);
        }
        if self.create_features.freeform.flatten.pick_target
            != GuiFreeformFlattenPickTarget::Vertices
        {
            return Ok(Some(false));
        }
        let Some(active) = self.active_freeform_box_world_vertices(document)? else {
            return Ok(Some(false));
        };
        let picked = pick_nearest_vertex(
            line,
            &active.world_verts,
            &self.create_features.freeform.flatten.selected_vertices,
        );
        let Some(idx) = picked else {
            return Ok(Some(false));
        };
        let selected = &mut self.create_features.freeform.flatten.selected_vertices;
        if !selected.contains(&idx) {
            selected.push(idx);
        }
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    fn commit_freeform_flatten(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        if !self.create_features.freeform.flatten.preview_ready() {
            return Ok(false);
        }
        let Some(active) = self.active_freeform_box_world_vertices(document)? else {
            return Ok(false);
        };
        let indices = self
            .create_features
            .freeform
            .flatten
            .selected_vertices
            .clone();
        let selected_world: Vec<[f64; 3]> = indices
            .iter()
            .filter_map(|&idx| active.world_verts.get(idx).copied())
            .collect();
        let normal = self.flatten_target_normal(document, &selected_world)?;
        let targets_world = project_points_onto_plane(&selected_world, normal);
        let entry = self
            .create_features
            .freeform
            .flatten
            .committed_overrides
            .entry((document, form_id))
            .or_default();
        for (&idx, &target_w) in indices.iter().zip(targets_world.iter()) {
            entry.insert(
                idx,
                world_to_local(&active.plane, active.spec.center_cm, target_w),
            );
        }
        self.create_features.freeform.flatten.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn freeform_flatten_overlay_triangles(
        &self,
        document: u64,
    ) -> Result<Vec<ViewportTriangle>, String> {
        let flatten = &self.create_features.freeform.flatten;
        if !flatten.active || flatten.selected_vertices.is_empty() {
            return Ok(Vec::new());
        }
        let Some(active) = self.active_freeform_box_world_vertices(document)? else {
            return Ok(Vec::new());
        };
        let selected_world: Vec<[f64; 3]> = flatten
            .selected_vertices
            .iter()
            .filter_map(|&idx| active.world_verts.get(idx).copied())
            .collect();
        if selected_world.is_empty() {
            return Ok(Vec::new());
        }
        let targets = if flatten.preview_ready() {
            let normal = self.flatten_target_normal(document, &selected_world)?;
            Some(project_points_onto_plane(&selected_world, normal))
        } else {
            None
        };
        Ok(build_flatten_preview_triangles(
            &selected_world,
            targets.as_deref(),
            flatten.mode == GuiFreeformFlattenMode::ParallelPlane,
        ))
    }

    fn flatten_target_normal(
        &self,
        document: u64,
        selected_world: &[[f64; 3]],
    ) -> Result<[f64; 3], String> {
        let flatten = &self.create_features.freeform.flatten;
        match flatten.mode {
            GuiFreeformFlattenMode::AutoFit => Ok(fit_plane_normal(selected_world)),
            GuiFreeformFlattenMode::ParallelPlane => {
                let Some((plane_ref, _)) = flatten.plane.as_ref() else {
                    return Ok(fit_plane_normal(selected_world));
                };
                let plane = self.resolve_freeform_plane_ref(document, plane_ref)?;
                Ok(plane.normal())
            }
        }
    }

    fn active_freeform_box_world_vertices(
        &self,
        document: u64,
    ) -> Result<Option<ActiveBoxVertices>, String> {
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
        let Some(spec) = def.primitives().iter().find_map(|p| match p {
            FreeformPrimitive::Box(spec) => Some(spec.clone()),
            _ => None,
        }) else {
            return Ok(None);
        };
        let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
        let (mut cage_verts, _) = build_box_control_cage(&spec);
        if let Some(overrides) = self
            .create_features
            .freeform
            .flatten
            .committed_overrides
            .get(&(document, form_id))
        {
            for (&idx, &pos) in overrides {
                if let Some(slot) = cage_verts.get_mut(idx) {
                    *slot = pos;
                }
            }
        }
        let world_verts = cage_verts
            .into_iter()
            .map(|p| local_to_world(&plane, spec.center_cm, p))
            .collect();
        Ok(Some(ActiveBoxVertices {
            plane,
            spec,
            world_verts,
        }))
    }
}
