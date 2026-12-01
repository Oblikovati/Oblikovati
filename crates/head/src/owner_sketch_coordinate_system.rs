// SPDX-License-Identifier: GPL-2.0-only
//! Interactive finished-sketch Edit Coordinate System state, picking, and commit (#3907).
use super::super::*;
use super::owner_work_point::pick::ray_point_distance;
use oblikovati_gui::{
    GuiSketchCoordAction, GuiSketchCoordState, GuiSketchCoordTarget, GuiSketchCoordView,
};
use oblikovati_model::{
    document_sketch::{
        DocumentSketchId, SketchAxisReference, SketchFrameAxisEdit, SketchFrameEditDefinition,
        SketchFrameOrigin, SketchFrameTopologyOrigin,
    },
    feature::work_axis::WorkAxisReference,
    sketch::{SketchFrameAlignment, SketchFrameAxis, SketchPlane},
};

const TRIAD_LENGTH_CM: f64 = 2.0;
const ORIGIN_RAY_TOLERANCE_CM: f64 = 0.35;
const AXIS_RAY_TOLERANCE_CM: f64 = 0.25;

#[derive(Default)]
pub(in crate::owner) struct SketchCoordOwnerState {
    pub(super) active: Option<ActiveSketchCoordEdit>,
}

#[derive(Clone)]
pub(super) struct ActiveSketchCoordEdit {
    pub(super) document: u64,
    pub(super) sketch: DocumentSketchId,
    pub(super) target: Option<GuiSketchCoordTarget>,
    pub(super) base_plane: SketchPlane,
    pub(super) preview_plane: SketchPlane,
    pub(super) pending_origin: Option<SketchFrameOrigin>,
    pub(super) pending_alignment: Option<SketchFrameAxisEdit>,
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
    pub(in crate::owner) fn gui_sketch_coord_state(&self, document: u64) -> GuiSketchCoordState {
        let Some(state) = self.create_features.sketch_coord.active.as_ref() else {
            return GuiSketchCoordState::default();
        };
        if state.document != document || self.active_sketch_edit().is_some() {
            return GuiSketchCoordState::default();
        }
        let recipe = state.preview_plane.recipe();
        let origin = recipe.origin;
        let normal = state.preview_plane.normal();
        let tip = |dir: [f64; 3]| {
            [
                origin[0] + dir[0] * TRIAD_LENGTH_CM,
                origin[1] + dir[1] * TRIAD_LENGTH_CM,
                origin[2] + dir[2] * TRIAD_LENGTH_CM,
            ]
        };
        GuiSketchCoordState {
            active: Some(GuiSketchCoordView {
                document: state.document,
                sketch: state.sketch,
                target: state.target,
                can_flip: state.pending_alignment.is_some(),
                prompt: GuiSketchCoordTarget::prompt(state.target).to_owned(),
                origin_world: origin,
                x_tip_world: tip(recipe.x_axis),
                y_tip_world: tip(recipe.y_axis),
                z_tip_world: tip(normal),
                origin_pixel: None,
                x_pixel: None,
                y_pixel: None,
                z_pixel: None,
            }),
        }
    }

    pub(in crate::owner) fn sketch_coord_command(
        &mut self,
        action: GuiSketchCoordAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchCoordAction::Start { document, sketch } => {
                self.start_sketch_coord(document, sketch)
            }
            GuiSketchCoordAction::SelectTarget(target) => {
                let Some(state) = self.create_features.sketch_coord.active.as_mut() else {
                    return Ok(false);
                };
                state.target = Some(target);
                Ok(true)
            }
            GuiSketchCoordAction::PickOriginAxis(axis) => self.pick_sketch_coord_axis(axis),
            GuiSketchCoordAction::FlipAxis => self.flip_sketch_coord_axis(),
            GuiSketchCoordAction::Commit => self.commit_sketch_coord(),
            GuiSketchCoordAction::Cancel => {
                Ok(self.create_features.sketch_coord.active.take().is_some())
            }
        }
    }

    fn start_sketch_coord(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<bool, String> {
        if self.active_sketch_edit().is_some() {
            return Err("Finish the active sketch before editing its coordinate system".into());
        }
        let plane = self.resolve_current_sketch_plane(document, sketch)?;
        self.part_measure = None;
        self.create_features.sketch_coord.active = Some(ActiveSketchCoordEdit {
            document,
            sketch,
            target: None,
            base_plane: plane,
            preview_plane: plane,
            pending_origin: None,
            pending_alignment: None,
        });
        Ok(true)
    }

    fn resolve_current_sketch_plane(
        &self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<SketchPlane, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        if let Ok(evaluation) = self.part_scenes.current(session) {
            let datums = evaluation.datum_evaluation();
            if let Ok(plane) = snapshot.resolve_sketch_plane_with_datums(sketch, &datums) {
                return Ok(plane);
            }
        }
        snapshot
            .resolve_sketch_plane(sketch)
            .map_err(|cause| cause.to_string())
    }

    fn pick_sketch_coord_axis(&mut self, axis: WorkAxisReference) -> Result<bool, String> {
        let Some(mut state) = self.create_features.sketch_coord.active.clone() else {
            return Ok(false);
        };
        let frame_axis = match state.target {
            Some(GuiSketchCoordTarget::XAxis) => SketchFrameAxis::X,
            Some(GuiSketchCoordTarget::YAxis) => SketchFrameAxis::Y,
            _ => return Ok(false),
        };
        let reference = match axis {
            WorkAxisReference::OriginX => SketchAxisReference::OriginX,
            WorkAxisReference::OriginY => SketchAxisReference::OriginY,
            WorkAxisReference::OriginZ => SketchAxisReference::OriginZ,
            WorkAxisReference::Feature(id) => SketchAxisReference::Feature(id),
        };
        let candidate = SketchFrameAxisEdit {
            reference,
            axis: frame_axis,
            reverse: false,
        };
        let Ok(preview) = self.compute_sketch_coord_preview(
            state.document,
            state.base_plane,
            state.pending_origin.as_ref(),
            Some(candidate),
        ) else {
            return Ok(false);
        };
        state.pending_alignment = Some(candidate);
        state.preview_plane = preview;
        self.create_features.sketch_coord.active = Some(state);
        Ok(true)
    }

    fn flip_sketch_coord_axis(&mut self) -> Result<bool, String> {
        let Some(mut state) = self.create_features.sketch_coord.active.clone() else {
            return Ok(false);
        };
        let Some(mut alignment) = state.pending_alignment else {
            return Ok(false);
        };
        alignment.reverse = !alignment.reverse;
        let preview = self.compute_sketch_coord_preview(
            state.document,
            state.base_plane,
            state.pending_origin.as_ref(),
            Some(alignment),
        )?;
        state.pending_alignment = Some(alignment);
        state.preview_plane = preview;
        self.create_features.sketch_coord.active = Some(state);
        Ok(true)
    }

    fn commit_sketch_coord(&mut self) -> Result<bool, String> {
        let Some(state) = self.create_features.sketch_coord.active.take() else {
            return Ok(false);
        };
        if state.pending_origin.is_none() && state.pending_alignment.is_none() {
            return Ok(true);
        }
        let patch = SketchFrameEditDefinition {
            origin: state.pending_origin,
            alignment: state.pending_alignment,
        };
        let sketch = state.sketch;
        self.files
            .commands(state.document)
            .map_err(|cause| cause.to_string())?
            .run("Edit sketch coordinate system", move |snapshot, _| {
                snapshot
                    .sketches
                    .patch_frame_edit(sketch, patch.clone())
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_sketch_coord_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let Some(mut state) = self.create_features.sketch_coord.active.clone() else {
            return Ok(None);
        };
        if state.document != document {
            return Ok(None);
        }
        if let Some(target) = hit_test_triad_ray(line, state.preview_plane) {
            state.target = Some(target);
            self.create_features.sketch_coord.active = Some(state);
            return Ok(Some(true));
        }
        if state.target == Some(GuiSketchCoordTarget::Origin) {
            if let Some(key) = self.pick_circular_edge_on_ray(document, line, depth_window)? {
                let topo = SketchFrameTopologyOrigin::new(key)?;
                let origin = SketchFrameOrigin::Topology(topo);
                let preview = self.compute_sketch_coord_preview(
                    document,
                    state.base_plane,
                    Some(&origin),
                    state.pending_alignment,
                )?;
                state.pending_origin = Some(origin);
                state.preview_plane = preview;
                self.create_features.sketch_coord.active = Some(state);
                return Ok(Some(true));
            }
            if let Some(picked) = self.pick_solid_vertex_on_ray(document, line, depth_window)? {
                let topo = SketchFrameTopologyOrigin::new(picked.key)?;
                let origin = SketchFrameOrigin::Topology(topo);
                let preview = self.compute_sketch_coord_preview(
                    document,
                    state.base_plane,
                    Some(&origin),
                    state.pending_alignment,
                )?;
                state.pending_origin = Some(origin);
                state.preview_plane = preview;
                self.create_features.sketch_coord.active = Some(state);
                return Ok(Some(true));
            }
        }
        Ok(Some(false))
    }

    fn compute_sketch_coord_preview(
        &self,
        document: u64,
        base_plane: SketchPlane,
        origin: Option<&SketchFrameOrigin>,
        alignment: Option<SketchFrameAxisEdit>,
    ) -> Result<SketchPlane, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let resolved_origin = match origin {
            None => None,
            Some(SketchFrameOrigin::Position(at)) => Some(*at),
            Some(SketchFrameOrigin::Datum(reference)) => {
                let datums = self.part_scenes.current(session)?.datum_evaluation();
                let pt = oblikovati_model::document_sketch::SketchAxisResolver::frame_origin(
                    &datums, *reference,
                )
                .map_err(|cause| cause.to_string())?;
                Some(pt)
            }
            Some(SketchFrameOrigin::Topology(topo)) => {
                let evaluation = self.part_scenes.current(session)?;
                let pt = evaluation.inspect_body_reference(topo.source(), topo.key(), |body| {
                    body.frame_origin(session.history(), guid, topo.key())
                        .map_err(|cause| cause.to_string())
                })?;
                Some(pt)
            }
        };
        let resolved_alignment = match alignment {
            None => None,
            Some(axis_edit) => {
                let direction = match axis_edit.reference {
                    SketchAxisReference::OriginX => [1.0, 0.0, 0.0],
                    SketchAxisReference::OriginY => [0.0, 1.0, 0.0],
                    SketchAxisReference::OriginZ => [0.0, 0.0, 1.0],
                    SketchAxisReference::Feature(id) => {
                        let datums = self.part_scenes.current(session)?.datum_evaluation();
                        oblikovati_model::document_sketch::SketchAxisResolver::axis_direction(
                            &datums, id,
                        )
                        .map_err(|cause| cause.to_string())?
                    }
                };
                Some(SketchFrameAlignment {
                    direction,
                    axis: axis_edit.axis,
                    reverse: axis_edit.reverse,
                })
            }
        };
        base_plane
            .with_frame_edit(resolved_origin, resolved_alignment)
            .map_err(|cause| cause.to_string())
    }
}

fn hit_test_triad_ray(ray: [[f64; 3]; 2], plane: SketchPlane) -> Option<GuiSketchCoordTarget> {
    let recipe = plane.recipe();
    let origin = recipe.origin;
    if let Some((dist, _)) = ray_point_distance(ray, origin)
        && dist <= ORIGIN_RAY_TOLERANCE_CM
    {
        return Some(GuiSketchCoordTarget::Origin);
    }
    let x_dist = ray_segment_min_distance(ray, origin, recipe.x_axis, TRIAD_LENGTH_CM);
    let y_dist = ray_segment_min_distance(ray, origin, recipe.y_axis, TRIAD_LENGTH_CM);
    match (x_dist, y_dist) {
        (Some(xd), Some(yd)) if xd <= AXIS_RAY_TOLERANCE_CM && xd <= yd => {
            Some(GuiSketchCoordTarget::XAxis)
        }
        (_, Some(yd)) if yd <= AXIS_RAY_TOLERANCE_CM => Some(GuiSketchCoordTarget::YAxis),
        (Some(xd), _) if xd <= AXIS_RAY_TOLERANCE_CM => Some(GuiSketchCoordTarget::XAxis),
        _ => None,
    }
}

fn ray_segment_min_distance(
    ray: [[f64; 3]; 2],
    start: [f64; 3],
    dir: [f64; 3],
    length: f64,
) -> Option<f64> {
    let mut best: Option<f64> = None;
    for step in 2..=10 {
        let t = length * (f64::from(step) / 10.0);
        let point = [
            start[0] + dir[0] * t,
            start[1] + dir[1] * t,
            start[2] + dir[2] * t,
        ];
        if let Some((dist, _)) = ray_point_distance(ray, point) {
            best = Some(best.map_or(dist, |current| current.min(dist)));
        }
    }
    best
}
