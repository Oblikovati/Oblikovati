// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Fix constraint tool and Show Constraints pick mode.
use std::collections::BTreeSet;

#[path = "owner_spatial_sketch_fix_overlay.rs"]
mod fix_overlay;
pub(in crate::owner) use fix_overlay::{
    append_fix_lock_glyphs, spatial_arc_color, spatial_free_point_color, spatial_line_color,
};

use super::line::SpatialLineToolState;
use super::pick::ray_distance_to_point;
use super::select::ray_hits_arc;
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchFixConstraint},
};

pub(in crate::owner) const FIX_SELECT_PROMPT: &str = "Select sketch geometry to be constrained";
pub(in crate::owner) const SHOW_CONSTRAINTS_PROMPT: &str =
    "Select curve or point to show constraints";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpatialFixTarget {
    Point(SketchEntityId),
    Arc(SketchEntityId),
    Line(SketchEntityId),
}

impl SpatialFixTarget {
    fn entity_id(self) -> SketchEntityId {
        match self {
            Self::Point(id) | Self::Arc(id) | Self::Line(id) => id,
        }
    }
}

#[derive(Default)]
pub(in crate::owner) struct SpatialFixToolState {
    pub active: bool,
    pub show_constraints_pick: bool,
    pub show_constraints_status: Option<String>,
    pub shown_entities: BTreeSet<(u64, u64)>,
}

impl SpatialFixToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.show_constraints_pick = false;
        self.show_constraints_status = None;
        self.shown_entities.clear();
    }

    pub(in crate::owner) fn reset_tool(&mut self) {
        self.active = false;
        self.show_constraints_pick = false;
        self.show_constraints_status = None;
    }

    pub(in crate::owner) fn any_active(&self) -> bool {
        self.active || self.show_constraints_pick
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&str> {
        if self.show_constraints_pick {
            self.show_constraints_status
                .as_deref()
                .or(Some(SHOW_CONSTRAINTS_PROMPT))
        } else if self.active {
            Some(FIX_SELECT_PROMPT)
        } else {
            None
        }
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
    pub(in crate::owner) fn start_spatial_fix(&mut self) -> bool {
        self.deactivate_spatial_tools_for_fix();
        self.create_features.spatial_sketch.line.fix.active = true;
        true
    }

    pub(in crate::owner) fn start_spatial_show_constraints(&mut self) -> bool {
        if !self.active_spatial_sketch_has_geometry() {
            return false;
        }
        self.deactivate_spatial_tools_for_fix();
        self.create_features
            .spatial_sketch
            .line
            .fix
            .show_constraints_pick = true;
        true
    }

    fn deactivate_spatial_tools_for_fix(&mut self) {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        st.coincident.reset_for_sketch();
        st.colinear.reset_for_sketch();
        st.equal.reset_for_sketch();
        st.parallel.reset_for_sketch();
        st.perpendicular.reset_for_sketch();
        st.tangent.reset_for_sketch();
        st.fix.reset_tool();
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
    }

    pub(in crate::owner) fn pick_spatial_constraint_tool(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<bool>, String> {
        let st = &self.create_features.spatial_sketch.line;
        if st.dimension.active {
            return self
                .pick_spatial_dimension(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.trim.active {
            return self
                .pick_spatial_trim(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.extend.active {
            return self
                .pick_spatial_extend(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.split.active {
            return self
                .pick_spatial_split(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.transform.active {
            return self
                .pick_spatial_transform(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.mirror.active {
            return self
                .pick_spatial_mirror(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.fix.show_constraints_pick {
            return self
                .pick_spatial_show_constraints(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.fix.active {
            return self
                .pick_spatial_fix(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.parallel.active {
            return self
                .pick_spatial_parallel(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.perpendicular.active {
            return self
                .pick_spatial_perpendicular(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.tangent.active {
            return self
                .pick_spatial_tangent(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.on_face.active || st.smooth.active {
            return self.pick_spatial_on_face_or_smooth(document, sketch_id, ray, tol);
        }
        if st.equal.active {
            return self
                .pick_spatial_equal(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.colinear.active {
            return self
                .pick_spatial_colinear(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.coincident.active {
            return self
                .pick_spatial_coincident(document, sketch_id, ray, tol)
                .map(Some);
        }
        if st.bend.active {
            return self
                .pick_spatial_bend_corner(document, sketch_id, ray, tol)
                .map(Some);
        }
        Ok(None)
    }

    fn pick_spatial_fix(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some(target) = self.ray_pick_fix_target(document, sketch_id, ray, tol)? else {
            return Ok(false);
        };
        self.apply_spatial_fix_entity(document, sketch_id, target.entity_id())?;
        Ok(true)
    }

    fn pick_spatial_show_constraints(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        let Some((target, count)) =
            self.ray_pick_show_constraints(document, sketch_id, ray, tol)?
        else {
            return Ok(false);
        };
        let st = &mut self.create_features.spatial_sketch.line;
        st.fix
            .shown_entities
            .insert((sketch_id.0, target.entity_id().0));
        st.fix.show_constraints_status = Some(format!("{count} constraints"));
        st.pick_cue = (count > 0).then(|| format!("{count}. Constraint"));
        select_fix_target(st, sketch_id, target);
        Ok(true)
    }

    fn ray_pick_show_constraints(
        &self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<(SpatialFixTarget, usize)>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(None);
        };
        Ok(fix_overlay::pick_show_constraints_target(spatial, ray, tol))
    }

    fn ray_pick_fix_target(
        &self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<Option<SpatialFixTarget>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return Ok(None);
        };
        Ok(pick_fix_target(spatial, ray, tol))
    }

    pub(in crate::owner) fn apply_spatial_fix_entity(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        entity_id: SketchEntityId,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Fix", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mut fixes = current.fix_constraints().to_vec();
                if !fixes.iter().any(|f| f.entity == entity_id) {
                    let fid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    fixes.push(SpatialSketchFixConstraint {
                        id: fid,
                        entity: entity_id,
                        hidden: false,
                    });
                }
                let updated = current.with_fix_constraints(fixes)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }

    pub(in crate::owner) fn remove_spatial_fix_from_selected(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let Some(entity_id) =
            selected_fixable_entity(sketch_id, &self.create_features.spatial_sketch.line)
        else {
            return Ok(false);
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Remove Fix Constraints", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let fixes: Vec<_> = current
                    .fix_constraints()
                    .iter()
                    .copied()
                    .filter(|f| f.entity != entity_id)
                    .collect();
                let updated = current.with_fix_constraints(fixes)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.create_features
            .spatial_sketch
            .line
            .fix
            .shown_entities
            .remove(&(sketch_id.0, entity_id.0));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn handle_spatial_ready_button_press(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        position: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        if self.create_features.spatial_sketch.line.tool_active() {
            return Ok(false);
        }
        let Ok(ray) = window.view_line(position) else {
            return Ok(false);
        };
        let picked = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            pick_fix_target(spatial, ray, 0.35).filter(|t| spatial.is_entity_fixed(t.entity_id()))
        };
        let Some(target) = picked else {
            return Ok(false);
        };
        let st = &mut self.create_features.spatial_sketch.line;
        select_fix_target(st, sketch_id, target);
        Ok(true)
    }
}

fn select_fix_target(
    st: &mut SpatialLineToolState,
    sketch_id: DocumentSketchId,
    target: SpatialFixTarget,
) {
    st.selected_line = None;
    st.reposition_preview = false;
    st.arc.clear_selection();
    match target {
        SpatialFixTarget::Line(id) => st.selected_line = Some((sketch_id, id)),
        SpatialFixTarget::Arc(id) => st.arc.selected_arc = Some((sketch_id, id)),
        SpatialFixTarget::Point(id) => st.arc.selected_point = Some((sketch_id, id)),
    }
}

fn selected_fixable_entity(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
) -> Option<SketchEntityId> {
    st.selected_line
        .filter(|(sid, _)| *sid == sketch_id)
        .map(|(_, id)| id)
        .or_else(|| {
            st.arc
                .selected_arc
                .filter(|(sid, _)| *sid == sketch_id)
                .map(|(_, id)| id)
        })
        .or_else(|| {
            st.arc
                .selected_point
                .filter(|(sid, _)| *sid == sketch_id)
                .map(|(_, id)| id)
        })
}

fn pick_fix_target(
    spatial: &SpatialSketch,
    ray: [[f64; 3]; 2],
    tol: f64,
) -> Option<SpatialFixTarget> {
    let point_tol = tol.min(0.28);
    if let Some(pt) = spatial
        .points()
        .iter()
        .find(|pt| ray_distance_to_point(ray, pt.position) <= point_tol)
    {
        return Some(SpatialFixTarget::Point(pt.id));
    }
    if let Some(arc) = spatial
        .arcs()
        .iter()
        .find(|arc| ray_hits_arc(ray, spatial, arc, tol).is_some())
    {
        return Some(SpatialFixTarget::Arc(arc.id));
    }
    if let Some(line) = spatial.lines().iter().find(|line| {
        spatial
            .line_endpoints(line)
            .is_some_and(|(a, b)| super::owner_sweep::ray_hits_segment(ray, [a, b], tol))
    }) {
        return Some(SpatialFixTarget::Line(line.id));
    }
    None
}

pub(in crate::owner) fn fix_gui_fields(
    sketch_id: DocumentSketchId,
    st: &SpatialLineToolState,
    spatial_snap: Option<&SpatialSketch>,
) -> (bool, Vec<(DocumentSketchId, SketchEntityId)>) {
    let Some(sketch) = spatial_snap else {
        return (false, Vec::new());
    };
    let selected_fixed =
        selected_fixable_entity(sketch_id, st).is_some_and(|id| sketch.is_entity_fixed(id));
    let visible_glyphs = sketch
        .fix_constraints()
        .iter()
        .filter(|fix| {
            !fix.hidden
                && super::line::visibility::entity_glyph_shown(
                    sketch_id,
                    fix.entity,
                    st.constraint_visibility.applied.fix,
                    st,
                )
        })
        .map(|fix| (sketch_id, fix.entity))
        .collect();
    (selected_fixed, visible_glyphs)
}
