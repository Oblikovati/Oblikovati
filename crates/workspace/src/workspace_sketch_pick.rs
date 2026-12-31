// SPDX-License-Identifier: GPL-2.0-only

//! Mouse picks in the 2D sketch that the user edits (#4308).
//!
//! The viewport gives a position on the sketch plane. A position near an entity selects that entity,
//! and each other position is a free point.

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{constraint_of, edited_sketch, tool_session},
    workspace_sketch_spline_part::SplinePart,
};
use oblikovati_api::{types::SketchEntityKind, wire::CommandLineResult};
use oblikovati_command_core::{PanelValue, SketchOverlaySampler, SketchRenderPlane, ToolPick};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{
    PlacedSketch, Sketch2D, SketchConstraintSlice, SketchEntityId, SketchKernelService,
};
use oblikovati_storage::DocumentFiles;
use std::{borrow::Cow, sync::Arc};

/// The role of a picked sketch point; each other entity is a curve.
const POINT_ROLE: &str = "point";
const CURVE_ROLE: &str = "curve";

impl<F: DocumentFiles> Workspace<F> {
    /// The origin and the two axes of the edited sketch in model space.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.edited_sketch_axes().is_err());
    /// ```
    pub fn edited_sketch_axes(&mut self) -> Result<[[f64; 3]; 3], WorkspaceError> {
        let document = self.active_sketch_document()?;
        let sketch = edited_sketch(&self.state, document)?;
        let axes = self.state.read_sketch_owner(document, |evaluated, part| {
            Ok(evaluated.sketch_axes(part, sketch))
        });
        axes?.map_err(WorkspaceError::Invalid)
    }

    /// The entity of the edited sketch at most `radius` from `point`, with its nearest position.
    /// All lengths are in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_entity_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn sketch_entity_near(&self, point: [f64; 2], radius: f64) -> Option<(u64, [f64; 2])> {
        let found = SketchKernelService::pick_nearest(self.edited_geometry()?, point, radius)?;
        Some((found.entity.0, found.position))
    }

    /// Each entity of the edited sketch at most `radius` from `point`, with its kind: first the
    /// points and then the curves, the nearest one first. All lengths are in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_entities_near([0.0, 0.0], 0.5).is_empty());
    /// ```
    pub fn sketch_entities_near(
        &self,
        point: [f64; 2],
        radius: f64,
    ) -> Vec<(u64, SketchEntityKind)> {
        let Some(sketch) = self.edited_geometry() else {
            return Vec::new();
        };
        let near = SketchKernelService::pick_all_near(sketch, point, radius).into_iter();
        near.filter_map(|found| Some((found.entity.0, sketch.entity_kind(found.entity).ok()?)))
            .collect()
    }

    /// The place of the nearest sketch point at most `radius` from `point`, in centimeters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_point_near([0.0, 0.0], 0.5), None);
    /// ```
    pub fn sketch_point_near(&self, point: [f64; 2], radius: f64) -> Option<[f64; 2]> {
        let sketch = self.edited_geometry()?;
        let near = SketchKernelService::pick_all_near(sketch, point, radius).into_iter();
        let mut points = near.filter_map(|found| sketch.point(found.entity).ok());
        points.next().map(|found| found.position)
    }

    /// The line or arc in the open sketch whose midpoint is within `radius` (cm) of `point`, nearest first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(
    ///     Workspace::new(MemoryDocumentFiles::default()).sketch_midpoint_entity_near([0.0, 0.0], 0.1),
    ///     None
    /// );
    /// ```
    pub fn sketch_midpoint_entity_near(&self, point: [f64; 2], radius: f64) -> Option<u64> {
        let sketch = self.edited_geometry()?;
        let lines = sketch.lines().iter().filter_map(|line| {
            let [a, b] = line.endpoints.map(|end| sketch.point(end).ok());
            let (a, b) = (a?.position, b?.position);
            Some((line.id, [0, 1].map(|axis| (a[axis] + b[axis]) * 0.5)))
        });
        let arcs = sketch.arcs().iter();
        let arcs = arcs.filter_map(|arc| Some((arc.id, sketch.arc_midpoint(arc.id).ok()?)));
        let middles = lines.chain(arcs).filter_map(|(id, at)| {
            let distance = (point[0] - at[0]).hypot(point[1] - at[1]);
            (distance <= radius).then_some((distance, id.0))
        });
        let nearest = middles.min_by(|(d1, _), (d2, _)| d1.total_cmp(d2));
        nearest.map(|(_, id)| id)
    }

    /// Give a click on the sketch plane to the active sketch tool. A tool that has all its picks
    /// changes the sketch as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.pick_with_sketch_tool([1.0, 2.0], 0.1).error.is_empty());
    /// ```
    pub fn pick_with_sketch_tool(&mut self, point: [f64; 2], radius: f64) -> CommandLineResult {
        if let Some(step) = self.pick_for_pattern(point, radius) {
            return step;
        }
        let pick = self.sketch_pick_at(point, radius);
        let pick = self.beside_taken_curve(pick, (point, radius));
        let pick = self.with_midpoint_role(pick, (point, radius));
        let step = self.state.repl.apply_viewport_pick(pick);
        let step = self.commit_finished_tool(step);
        let step = self.with_repeated_pair(step);
        self.place_line_segments(step)
    }

    /// The step with the refusal of Symmetric for two picks that are symmetric already.
    fn with_repeated_pair(&self, step: CommandLineResult) -> CommandLineResult {
        let tool = self.state.repl.active_tool();
        let relation = tool.and_then(|tool| constraint_of(tool.command_id()));
        let picks = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        let checked = relation
            .zip(self.edited_geometry())
            .map(|(relation, sketch)| relation.refuse_repeated_pair(&picks, sketch));
        match checked {
            Some(Err(cause)) if step.error.is_empty() => CommandLineResult {
                error: cause.to_string(),
                ..step
            },
            _ => step,
        }
    }

    /// Collinear lines can lie on each other, and rounding then decides which one is nearest. A
    /// relation that has one of them takes the other one (`collinear-07`).
    fn beside_taken_curve(&self, pick: ToolPick, place: ([f64; 2], f64)) -> ToolPick {
        let other = || {
            let ToolPick::Entity { id, .. } = &pick else {
                return None;
            };
            let id = id.split('@').next()?.parse().ok()?;
            let taken = self.entities_of_relation_tool();
            let sketch = self.edited_geometry().filter(|_| taken.contains(&id))?;
            SketchKernelService::overlapping_curve(sketch, place, (id, &taken))
        };
        match other() {
            Some((id, at)) => entity_at(id, at, CURVE_ROLE),
            None => pick,
        }
    }

    fn entities_of_relation_tool(&self) -> Vec<u64> {
        let tool = self.state.repl.active_tool();
        let relation = tool.filter(|tool| constraint_of(tool.command_id()).is_some());
        let values = relation.map(|tool| tool.commit_values());
        match values.unwrap_or_default().get("entities") {
            Some(PanelValue::Selection(ids)) => {
                ids.iter().filter_map(|id| id.parse().ok()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// A pick of a line or arc near its midpoint tells that place, because a relation can use it as a point.
    fn with_midpoint_role(&self, pick: ToolPick, (point, radius): ([f64; 2], f64)) -> ToolPick {
        let curve = self.sketch_midpoint_entity_near(point, radius);
        match (pick, curve) {
            (ToolPick::Entity { id, role }, Some(curve))
                if role == CURVE_ROLE && id.split('@').next() == Some(&curve.to_string()) =>
            {
                let role = self.midpoint_role(curve).into();
                ToolPick::Entity { id, role }
            }
            (pick, _) => pick,
        }
    }

    fn midpoint_role(&self, curve: u64) -> &'static str {
        let geometry = self.edited_geometry();
        if geometry.is_some_and(|sketch| sketch.arc(SketchEntityId(curve)).is_ok()) {
            return SketchConstraintSlice::ARC_MIDPOINT_ROLE;
        }
        let is_fixed = self.edited_placed_sketch();
        match is_fixed.is_some_and(|sketch| sketch.has_only_fixed_geometry(&[curve])) {
            true => SketchConstraintSlice::FIXED_MIDPOINT_ROLE,
            false => SketchConstraintSlice::MIDPOINT_ROLE,
        }
    }

    /// True when the view must turn to a sketch that the user opens (part options).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).looks_at_sketch_plane());
    /// ```
    pub fn looks_at_sketch_plane(&self) -> bool {
        let options = &self.state.shell.part_options;
        options
            .look_at_sketch_plane
            .as_deref()
            .copied()
            .unwrap_or(true)
    }

    /// The strokes for a cursor position of the edited sketch and its pick radius: the selected
    /// entities and `marked` entities, the entity at the cursor, and what a click of the active sketch tool makes. `plane` has the axes of [`Self::edited_sketch_axes`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.preview_sketch_click(None, SketchRenderPlane::XY, &[]).is_none());
    /// ```
    pub fn preview_sketch_click(
        &self,
        cursor: Option<([f64; 2], f64)>,
        plane: SketchRenderPlane,
        marked: &[u64],
    ) -> Option<Arc<dyn SketchOverlaySampler>> {
        let (sketch, sketch_id, session, params) = self.preview_click_context()?;
        let (sketch, copies) = self.with_selected_blocks(sketch);
        let tool = self.state.repl.active_tool();
        let values = tool.map(|t| t.commit_values()).unwrap_or_default();
        let (sketch, values) = self.with_picked_images(sketch, values);
        let sketch = sketch.as_ref();
        let cmd = tool.map(|t| (t.command_id(), &values));
        let pick = cursor.map(|(point, radius)| self.sketch_pick_at(point, radius));
        let strong = [self.marked_sketch_entities(sketch, marked), copies].concat();
        let relations = self.selected_sketch_constraints();
        let selected: SelectedItems<'_> = (&strong, &relations, &self.selected_spline_parts());
        let meta = ((sketch, plane), params, (&session, sketch_id.0));
        Some(run_preview_click(cmd, pick.as_ref(), selected, meta))
    }

    /// The strokes with `entities` in the color of the item below the pointer.
    ///
    /// # Example
    /// `workspace.point_out_sketch_entities(strokes, plane, &related)`
    pub fn point_out_sketch_entities(
        &self,
        strokes: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        entities: &[u64],
    ) -> Arc<dyn SketchOverlaySampler> {
        match self.edited_geometry() {
            Some(sketch) if !entities.is_empty() => {
                SketchKernelService::point_out(strokes, plane, sketch, entities)
            }
            _ => strokes,
        }
    }

    /// The strokes with `entities` at the place where a move by `by` centimeters puts them.
    ///
    /// # Example
    /// `workspace.preview_sketch_move(strokes, plane, (&picked, [1.0, 0.0]))`
    pub fn preview_sketch_move(
        &self,
        strokes: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        moved: (&[u64], [f64; 2]),
    ) -> Arc<dyn SketchOverlaySampler> {
        let (entities, by) = moved;
        match self.with_image_frames(entities) {
            Some((sketch, shown)) => {
                SketchKernelService::preview_move(strokes, plane, &sketch, (&shown, by))
            }
            None => strokes,
        }
    }
}

/// The entities, the relations and the parts of splines that are selected.
type SelectedItems<'a> = (&'a [u64], &'a [u64], &'a [SplinePart]);

type PreviewMeta<'a> = (
    (&'a Sketch2D, SketchRenderPlane),
    &'a oblikovati_parameters::ParameterSheet,
    (&'a oblikovati_sketch::SketchWireSession, u64),
);

fn run_preview_click(
    cmd: Option<(
        &str,
        &std::collections::BTreeMap<String, oblikovati_command_core::PanelValue>,
    )>,
    pick: Option<&ToolPick>,
    selected: SelectedItems<'_>,
    (sketch_plane, params, session): PreviewMeta<'_>,
) -> Arc<dyn SketchOverlaySampler> {
    SketchKernelService::preview_click((cmd, pick), selected, sketch_plane, params, session)
}

impl<F: DocumentFiles> Workspace<F> {
    pub(crate) fn preview_click_context(
        &self,
    ) -> Option<(
        &Sketch2D,
        oblikovati_foundation::DocumentSketchId,
        oblikovati_sketch::SketchWireSession,
        &oblikovati_parameters::ParameterSheet,
    )> {
        let sketch = self.edited_geometry()?;
        let document = self.state.active_document_id()?;
        let sketch_id = edited_sketch(&self.state, document).ok()?;
        let session = tool_session(&self.state, document).ok()?;
        let parameters = self.state.sketch_parameters(document)?;
        Some((sketch, sketch_id, session, parameters))
    }

    /// The geometry with a copy of each selected block and the frame of each selected image, because
    /// they have no entity in the sketch that can show the selection. A tool works on the sketch itself.
    fn with_selected_blocks<'a>(&self, sketch: &'a Sketch2D) -> (Cow<'a, Sketch2D>, Vec<u64>) {
        let mut blocks = self.selected_sketch_blocks();
        blocks.extend(self.selected_open_images());
        if blocks.is_empty() || self.state.repl.active_tool().is_some() {
            return (Cow::Borrowed(sketch), Vec::new());
        }
        let geometry = self.state.active_document_id().and_then(|document| {
            let edited = edited_sketch(&self.state, document).ok()?;
            let sketches = self.state.sketches_of(document)?;
            sketches.geometry_with_blocks(edited, &blocks).ok()
        });
        geometry.map_or((Cow::Borrowed(sketch), Vec::new()), |(all, copies)| {
            (Cow::Owned(all), copies)
        })
    }

    fn marked_sketch_entities(&self, sketch: &Sketch2D, marked: &[u64]) -> Vec<u64> {
        let mut strong = self.selected_sketch_entities();
        strong.extend(
            marked
                .iter()
                .filter(|id| sketch.entity_kind(SketchEntityId(**id)).is_ok()),
        );
        let replaced = self.replaced_tool_sources();
        strong.retain(|id| !replaced.contains(id));
        strong
    }

    pub(crate) fn active_sketch_document(&self) -> Result<DocumentId, WorkspaceError> {
        self.state.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid("edited sketch: expected an active part, got none".into())
        })
    }

    pub(crate) fn edited_geometry(&self) -> Option<&Sketch2D> {
        self.edited_placed_sketch().map(PlacedSketch::geometry)
    }

    pub(crate) fn edited_placed_sketch(&self) -> Option<&PlacedSketch> {
        let document = self.state.active_document_id()?;
        let sketch = edited_sketch(&self.state, document).ok()?;
        self.state.sketches_of(document)?.get(sketch).ok()
    }
}

/// Which entity near a click a tool takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntityOrder {
    /// The ends and the centers of the curves come before the curves.
    PointsFirst,
    Nearest,
    /// Only a spline; its points and the other curves do not hide it.
    Spline,
}

/// The entity at most the radius from the point as a pick of a tool.
pub(crate) fn entity_pick(
    sketch: &Sketch2D,
    (point, radius): ([f64; 2], f64),
    order: EntityOrder,
) -> Option<ToolPick> {
    let near = || SketchKernelService::pick_all_near(sketch, point, radius).into_iter();
    let found = match order {
        EntityOrder::PointsFirst => near().next()?,
        EntityOrder::Nearest => SketchKernelService::pick_nearest(sketch, point, radius)?,
        EntityOrder::Spline => near().find(|it| sketch.spline(it.entity).is_ok())?,
    };
    let is_curve = found.curve.is_some();
    let role = if is_curve { CURVE_ROLE } else { POINT_ROLE };
    Some(entity_at(found.entity.0, found.position, role))
}

fn entity_at(id: u64, [x, y]: [f64; 2], role: &str) -> ToolPick {
    ToolPick::Entity {
        id: format!("{id}@{x} cm,{y} cm"),
        role: role.into(),
    }
}
