// SPDX-License-Identifier: GPL-2.0-only
//! The relation commands of the 3D sketch (#4431). A command asks for its items one after the
//! other, applies the relation after the last click, and then asks for the next first item.

use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::{
    types::{
        GEO3_D_COINCIDENT, GEO3_D_COLLINEAR, GEO3_D_EQUAL, GEO3_D_GROUND, GEO3_D_ON_FACE,
        GEO3_D_PARALLEL, GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_XY_PLANE,
        GEO3_D_PARALLEL_TO_XZ_PLANE, GEO3_D_PARALLEL_TO_Y_AXIS, GEO3_D_PARALLEL_TO_YZ_PLANE,
        GEO3_D_PARALLEL_TO_Z_AXIS, GEO3_D_PERPENDICULAR, GEO3_D_TANGENT, Geometric3DConstraintKind,
    },
    wire::{AddSketch3DConstraintArgs, METHOD_SKETCH3_D_ADD_CONSTRAINT},
};
use oblikovati_command_core::{OriginItem, SelectorKind};
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

/// What one click of a command can take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Takes {
    /// A point goes before a curve, because it is the smaller target.
    PointOrCurve,
    Curve,
    Line,
    LineOrArc,
    FaceOrPlane,
}

type Input = (&'static str, Takes);

struct SpatialRelation {
    command: &'static str,
    title: &'static str,
    kind: Geometric3DConstraintKind,
    inputs: &'static [Input],
}

const LINE: Input = ("Select line", Takes::Line);
const TWO_LINES: &[Input] = &[LINE, ("Select line, plane or axis", Takes::Line)];
const PLANE_INPUT: &[Input] = &[("Select line, arc or spline", Takes::Curve)];
const ANY_FIRST: Input = (
    "Select sketch geometry to be constrained",
    Takes::PointOrCurve,
);
const EQUAL_INPUTS: &[Input] = &[
    ("Select first line or arc to make equal", Takes::LineOrArc),
    (
        "Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift",
        Takes::LineOrArc,
    ),
];

const fn relation(
    command: &'static str,
    title: &'static str,
    kind: Geometric3DConstraintKind,
    inputs: &'static [Input],
) -> SpatialRelation {
    SpatialRelation {
        command,
        title,
        kind,
        inputs,
    }
}

static RELATIONS: [SpatialRelation; 14] = [
    relation(
        "Sketch3D.Coincident",
        "Coincident",
        GEO3_D_COINCIDENT,
        &[
            ANY_FIRST,
            ("Select geometry to constrain to", Takes::PointOrCurve),
        ],
    ),
    relation("Sketch3D.Parallel", "Parallel", GEO3_D_PARALLEL, TWO_LINES),
    relation(
        "Sketch3D.Perpendicular",
        "Perpendicular",
        GEO3_D_PERPENDICULAR,
        TWO_LINES,
    ),
    relation(
        "Sketch3D.Collinear",
        "Colinear",
        GEO3_D_COLLINEAR,
        TWO_LINES,
    ),
    relation("Sketch3D.Equal", "Equal", GEO3_D_EQUAL, EQUAL_INPUTS),
    relation("Sketch3D.Fix", "Fix", GEO3_D_GROUND, &[ANY_FIRST]),
    relation(
        "Sketch3D.Tangent",
        "Tangent",
        GEO3_D_TANGENT,
        &[
            ("Select spline", Takes::Curve),
            ("Select connected curve", Takes::Curve),
        ],
    ),
    relation(
        "Sketch3D.ParallelX",
        "X Parallel",
        GEO3_D_PARALLEL_TO_X_AXIS,
        &[LINE],
    ),
    relation(
        "Sketch3D.ParallelY",
        "Y Parallel",
        GEO3_D_PARALLEL_TO_Y_AXIS,
        &[LINE],
    ),
    relation(
        "Sketch3D.ParallelZ",
        "Z Parallel",
        GEO3_D_PARALLEL_TO_Z_AXIS,
        &[LINE],
    ),
    relation(
        "Sketch3D.ParallelXY",
        "XY Parallel",
        GEO3_D_PARALLEL_TO_XY_PLANE,
        PLANE_INPUT,
    ),
    relation(
        "Sketch3D.ParallelYZ",
        "YZ Parallel",
        GEO3_D_PARALLEL_TO_YZ_PLANE,
        PLANE_INPUT,
    ),
    relation(
        "Sketch3D.ParallelXZ",
        "XZ Parallel",
        GEO3_D_PARALLEL_TO_XZ_PLANE,
        PLANE_INPUT,
    ),
    relation(
        "Sketch3D.OnFace",
        "On Face",
        GEO3_D_ON_FACE,
        &[
            ("Select point, line, arc or spline", Takes::PointOrCurve),
            ("Select plane or select face for points", Takes::FaceOrPlane),
        ],
    ),
];

/// The running command and the items that it has.
pub(in crate::runtime) struct SpatialRelationTool {
    relation: &'static SpatialRelation,
    /// A command ends when its sketch is not the open one.
    sketch: (DocumentId, DocumentSketchId),
    picks: Vec<(u64, bool)>,
    face_ref: Option<String>,
    /// The origin plane of the last relation that the command made.
    pub(super) applied_plane: Option<OriginItem>,
}

impl SpatialRelationTool {
    fn new(relation: &'static SpatialRelation, sketch: (DocumentId, DocumentSketchId)) -> Self {
        Self {
            relation,
            sketch,
            picks: Vec::new(),
            face_ref: None,
            applied_plane: None,
        }
    }

    fn input(&self) -> Input {
        let next = self.picks.len().min(self.relation.inputs.len() - 1);
        self.relation.inputs[next]
    }

    /// The API takes the point of a coincidence first, but the user can click it second.
    fn ordered_ids(&self) -> Vec<u64> {
        let mut picks = self.picks.clone();
        picks.sort_by_key(|(_, is_point)| !is_point);
        picks.into_iter().map(|(id, _)| id).collect()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Start a relation command of the 3D sketch; false for each other command.
    pub(in crate::runtime) fn try_start_spatial_relation(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let Some(relation) = RELATIONS.iter().find(|it| it.command == command) else {
            return Ok(false);
        };
        let sketch = self
            .open_spatial_sketch()
            .ok_or_else(|| format!("{}: expected an open 3D sketch", relation.title))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.spatial_relation = Some(SpatialRelationTool::new(relation, sketch));
        self.show_relation_prompt();
        Ok(true)
    }

    pub(in crate::runtime) fn open_spatial_sketch(&self) -> Option<(DocumentId, DocumentSketchId)> {
        let document = self.workspace.active_document()?.id();
        Some((document, self.edited_spatial_sketch()?))
    }

    fn show_relation_prompt(&mut self) {
        if let Some(tool) = &self.frame.spatial_relation {
            self.status_message = tool.input().0.into();
        }
    }

    /// Escape first takes away the cue of a pick, and then ends the command; false when none runs.
    pub(in crate::runtime) fn end_spatial_relation(&mut self) -> bool {
        let Some(tool) = &self.frame.spatial_relation else {
            return false;
        };
        let keeps_pick =
            tool.relation.kind == GEO3_D_TANGENT || tool.relation.kind == GEO3_D_ON_FACE;
        let clears_cue_first = tool.relation.kind == GEO3_D_EQUAL
            || (tool.relation.kind == GEO3_D_PERPENDICULAR && !tool.picks.is_empty());
        if clears_cue_first && self.frame.spatial_pick.take().is_some() {
            return true;
        }
        let picked = self.relation_items().unwrap_or_default();
        self.frame.spatial_relation = None;
        for item in picked.into_iter().filter(|_| keeps_pick) {
            self.click_model_item(item, ClickMode::Replace);
        }
        self.status_message = "Ready".into();
        true
    }

    /// The items that the running command has, as the view outlines them.
    pub(in crate::runtime) fn relation_items(&self) -> Option<Vec<String>> {
        let tool = self.frame.spatial_relation.as_ref()?;
        let items = tool.picks.iter().map(|(id, is_point)| match is_point {
            true => format!("point:{id}"),
            false => format!("entity:{id}"),
        });
        Some(items.collect())
    }

    /// Give a left click to the running command; false when the event is not for it.
    pub(in crate::runtime) fn try_route_relation_click(&mut self, event: &ViewportEvent) -> bool {
        let Some(position) = left_press_position(event) else {
            return false;
        };
        if self.frame.popup_open {
            return false;
        }
        let open = self.open_spatial_sketch();
        let running = self.frame.spatial_relation.as_ref();
        if running.is_none_or(|tool| Some(tool.sketch) != open) {
            return self.choose_marks_at(position);
        }
        if let Err(reason) = self.pick_for_relation(position) {
            self.status_message = reason;
        }
        true
    }

    fn pick_for_relation(&mut self, position: [i32; 2]) -> Result<(), String> {
        let Some((prompt, takes)) = self.frame.spatial_relation.as_ref().map(|it| it.input())
        else {
            return Ok(());
        };
        if takes == Takes::FaceOrPlane {
            return self.pick_face_for_relation(prompt, position);
        }
        let pick = self
            .relation_item(takes, position)?
            .ok_or_else(|| format!("{prompt}: nothing suitable at this point"))?;
        self.record_relation_pick(position, prompt, pick)
    }

    fn pick_face_for_relation(&mut self, prompt: &str, position: [i32; 2]) -> Result<(), String> {
        let face_ref = self
            .spatial_face_or_plane_at(position)?
            .ok_or_else(|| format!("{prompt}: nothing suitable at this point"))?;
        if let Some(tool) = self.frame.spatial_relation.as_mut() {
            tool.face_ref = Some(face_ref);
        }
        self.apply_relation()?;
        self.show_relation_prompt();
        Ok(())
    }

    fn spatial_face_or_plane_at(&mut self, position: [i32; 2]) -> Result<Option<String>, String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        let line = [ray.origin, ray.direction];
        for kind in [SelectorKind::Face, SelectorKind::WorkPlane] {
            let found = self
                .workspace
                .pick_spatial_item(kind, line, &spans, aperture)
                .map_err(|cause| cause.to_string())?;
            if let Some((item, _)) = found {
                return Ok(Some(item));
            }
        }
        Ok(None)
    }

    fn record_relation_pick(
        &mut self,
        position: [i32; 2],
        prompt: &str,
        pick: (u64, bool),
    ) -> Result<(), String> {
        let Some(is_complete) = self.push_relation_pick(prompt, pick)? else {
            return Ok(());
        };
        self.note_relation_pick(position, pick);
        if is_complete {
            self.apply_relation()?;
        }
        self.show_relation_prompt();
        Ok(())
    }

    fn push_relation_pick(
        &mut self,
        prompt: &str,
        pick: (u64, bool),
    ) -> Result<Option<bool>, String> {
        let Some(tool) = self.frame.spatial_relation.as_mut() else {
            return Ok(None);
        };
        if tool.picks.contains(&pick) {
            return Err(format!("{prompt}: the item is selected already"));
        }
        tool.picks.push(pick);
        Ok(Some(tool.picks.len() == tool.relation.inputs.len()))
    }

    /// The identity of the item at `position`, and true for a point.
    fn relation_item(
        &mut self,
        takes: Takes,
        position: [i32; 2],
    ) -> Result<Option<(u64, bool)>, String> {
        if takes == Takes::PointOrCurve
            && let Some(point) = self.own_spatial_item(SelectorKind::Vertex, "point:", position)?
        {
            return Ok(Some((point, true)));
        }
        let curve = self.own_spatial_item(SelectorKind::SketchEntity, "entity:", position)?;
        Ok(curve
            .filter(|id| self.relation_takes(takes, *id))
            .map(|id| (id, false)))
    }

    /// The point or else the curve of the open 3D sketch at `position`.
    pub(in crate::runtime) fn point_or_curve_at(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<u64>, String> {
        let item = self.relation_item(Takes::PointOrCurve, position)?;
        Ok(item.map(|(id, _)| id))
    }

    pub(in crate::runtime) fn own_spatial_item(
        &mut self,
        kind: SelectorKind,
        prefix: &str,
        position: [i32; 2],
    ) -> Result<Option<u64>, String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        let line = [ray.origin, ray.direction];
        let found = self
            .workspace
            .pick_spatial_item(kind, line, &spans, aperture);
        let found = found.map_err(|cause| cause.to_string())?;
        // A corner of the model has another prefix: a relation is between items of the sketch.
        Ok(found.and_then(|(item, _)| item.strip_prefix(prefix)?.parse().ok()))
    }

    fn relation_takes(&self, takes: Takes, id: u64) -> bool {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let Some(sketch) = sketches.into_iter().flatten().find(|it| it.editing()) else {
            return false;
        };
        let is_line = || sketch.lines().iter().any(|l| l.id.0 == id);
        let handles = sketch.spline_handles();
        let is_handle = || handles.iter().any(|h| h.spline.0 == id || h.id.0 == id);
        let is_arc = || sketch.arcs().iter().any(|a| a.id.0 == id);
        match takes {
            Takes::PointOrCurve | Takes::Curve => true,
            Takes::Line => is_line() || is_handle(),
            Takes::LineOrArc => is_line() || is_arc(),
            Takes::FaceOrPlane => false,
        }
    }

    /// Apply the relation as one undo step. A refusal also starts again with the first item.
    fn apply_relation(&mut self) -> Result<(), String> {
        let Some(tool) = self.frame.spatial_relation.as_mut() else {
            return Ok(());
        };
        let (relation, entities) = (tool.relation, tool.ordered_ids());
        let has_point = tool.picks.iter().any(|(_, is_point)| *is_point);
        let face_ref = tool.face_ref.take().unwrap_or_default();
        tool.picks.clear();
        tool.applied_plane = None;
        if relation.kind == GEO3_D_COINCIDENT && !has_point {
            return Err("Coincident: expected a point as one of the two items".into());
        }
        let keep_cue = relation.kind == GEO3_D_EQUAL
            && matches!(entities.as_slice(), [a, b]
                if self.workspace.is_separate_spatial_line_pair(*a, *b));
        self.commit_relation(relation, entities, face_ref, keep_cue)
    }

    fn commit_relation(
        &mut self,
        relation: &SpatialRelation,
        entities: Vec<u64>,
        face_ref: String,
        keep_cue: bool,
    ) -> Result<(), String> {
        let needs_host = !face_ref.is_empty();
        self.workspace
            .commit_sketch3d_batch(relation.title, needs_host, |sid| {
                encode_spatial_constraint(sid, &relation.kind, entities, face_ref)
            })
            .map_err(|cause| format!("{}: {cause}", relation.title))?;
        self.note_related_plane(&relation.kind);
        if !keep_cue {
            self.frame.spatial_pick = None;
        }
        self.sync_display_from_workspace().map(drop)
    }
}

fn left_press_position(event: &ViewportEvent) -> Option<[i32; 2]> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) => Some(*position),
        _ => None,
    }
}

fn encode_spatial_constraint(
    sketch_index: i64,
    kind: &Geometric3DConstraintKind,
    entities: Vec<u64>,
    face_ref: String,
) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError> {
    let args = AddSketch3DConstraintArgs {
        sketch_index,
        kind: kind.0.to_string(),
        entities: Some(entities),
        face_ref,
    };
    let payload =
        serde_json::to_vec(&args).map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
    Ok(vec![(METHOD_SKETCH3_D_ADD_CONSTRAINT.into(), payload)])
}
