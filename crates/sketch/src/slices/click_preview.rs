// SPDX-License-Identifier: GPL-2.0-only

//! What the next click of a 2D sketch command does, before the user clicks (#4308).

use super::{
    SketchConstraintKind, SketchToolKind, SketchToolSlice, SketchWireSession,
    constraint_meta::constraint_meta,
    equation_shape::equation_preview,
    line_inference::LineInference,
    offset_shape::previewed_source,
    pattern_region::fill_lines,
    pattern_shape::{Copies, PatternPreview, edited_pattern, pattern_preview, skipped_copies},
    pattern_stage::is_pattern,
    tool_eval::{SketchEvalContext, continued_arc, draws_lines, draws_shape, edit_sketch},
    tool_place::placement,
    tool_recipe::{CHAIN, SketchToolRecipe, TANGENT_ARC, ToolPoint},
    tool_request::uses_contract,
    tool_session::SketchInteractiveTool,
    tool_steps::missing_picks,
    transform_policy::keeps_dimensions,
    transform_stage::has_center,
};
use crate::{
    annotation::{half_axis, held_axis},
    kernel::{SketchKernelService, planar_curve::sketch::placement_geometry},
    presentation::{SketchClickStrokes, with_above},
    sketch::{Sketch2D, SketchEntityId, SketchPlacementRecipe},
};
use oblikovati_command_core::{
    CommandSlice, InteractiveTool, PanelValue, SketchOverlaySampler, SketchRenderPlane,
    ToolLaunchMode, ToolPick,
};
use oblikovati_foundation::{DomainError, RecipeIdAllocator, SketchConstraintId};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};
use std::{borrow::Cow, collections::BTreeMap, sync::Arc};

/// The entities, the relations, and the polygon segments and handles of splines that the user
/// selected.
type SelectedItems<'a> = (&'a [u64], &'a [u64], &'a [(SketchEntityId, usize)]);
type PanelValues = BTreeMap<String, PanelValue>;
/// The relations that turn or align the major axis of an ellipse.
const AXIS_RELATIONS: [SketchConstraintKind; 5] = [
    SketchConstraintKind::Horizontal,
    SketchConstraintKind::Vertical,
    SketchConstraintKind::Parallel,
    SketchConstraintKind::Perpendicular,
    SketchConstraintKind::Collinear,
];
type Shape = (Sketch2D, Vec<SketchEntityId>);

impl SketchKernelService {
    /// The strokes for a cursor at `pick`: the selected entities, the axes that the selected
    /// relations hold, the entity at the cursor, the
    /// entities that `command` holds, and the shape that a click makes. `command` is a sketch
    /// command with its values.
    ///
    /// A click that makes no shape has no preview; the click itself tells the reason.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// use oblikovati_sketch::{Sketch2D, SketchKernelService};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let strokes = SketchKernelService::preview_click(
    ///     (None, None), (&[], &[], &[]), (&Sketch2D::default(), SketchRenderPlane::XY), &sheet,
    ///     (&Default::default(), 1),
    /// );
    /// assert!(strokes.sample(0.1, &Default::default()).unwrap().items.is_empty());
    /// ```
    pub fn preview_click(
        (command, pick): (Option<(&str, &PanelValues)>, Option<&ToolPick>),
        (selected, relations, parts): SelectedItems<'_>,
        (sketch, plane): (&Sketch2D, SketchRenderPlane),
        parameters: &ParameterSheet,
        (session, sketch_id): (&SketchWireSession, u64),
    ) -> Arc<dyn SketchOverlaySampler> {
        let mut strokes = pattern_strokes(command, (sketch, plane), parameters);
        let own = || preview_result(command, pick, sketch, parameters, session, sketch_id);
        let result = strokes.result.take().or_else(own);
        let strokes = SketchClickStrokes {
            result,
            used: used_preview_entities(command, sketch, parameters),
            selected: selected.iter().copied().map(SketchEntityId).collect(),
            lines: selected_lines(sketch, relations, parts),
            handle_ends: handle_ends(sketch, parts),
            ..strokes
        };
        Arc::new(with_pointer(strokes, command, pick))
    }

    /// The strokes `under` with `entities` above them in the color of the item below the pointer.
    /// The pointer on the mark of a relation shows the geometry of that relation this way.
    ///
    /// # Example
    /// `SketchKernelService::point_out(strokes, plane, &sketch, &[7])`
    pub fn point_out(
        under: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
        sketch: &Sketch2D,
        entities: &[u64],
    ) -> Arc<dyn SketchOverlaySampler> {
        let index = sketch.read_index();
        let entities = entities.iter().copied().map(SketchEntityId);
        let hovered = entities.filter(|id| index.entity_ids().contains(id));
        let above = SketchClickStrokes {
            used: (sketch.clone(), Vec::new()),
            hovered: hovered.collect(),
            ..no_strokes(plane)
        };
        with_above(under, above)
    }
}

/// Add the entity below the pointer, and the axis that the relation command takes from it. Also a
/// selected entity is green there: the user sees what the next click takes (#4430). An entity that
/// the open command uses already keeps its color.
fn with_pointer(
    mut strokes: SketchClickStrokes,
    command: Option<(&str, &PanelValues)>,
    pick: Option<&ToolPick>,
) -> SketchClickStrokes {
    let (sketch, used) = &strokes.used;
    let below = pick.and_then(|pick| entity_below(pick, sketch));
    let axis = below.and_then(|id| taken_axis(command, id, sketch));
    let is_free = |id: &SketchEntityId| !used.contains(id);
    let hovered = below.filter(is_free).into_iter().collect();
    (strokes.hovered, strokes.hovered_axis) = (hovered, axis);
    strokes
}

/// Only the parts of the strokes that belong to patterns.
fn pattern_strokes(
    command: Option<(&str, &PanelValues)>,
    (sketch, plane): (&Sketch2D, SketchRenderPlane),
    parameters: &ParameterSheet,
) -> SketchClickStrokes {
    let (pattern, skipped) = open_pattern(command, sketch, parameters);
    SketchClickStrokes {
        result: pattern.copies,
        skipped,
        fill: pattern.regions.iter().flat_map(fill_lines).collect(),
        markers: pattern.markers,
        ..no_strokes(plane)
    }
}

pub(super) fn no_strokes(plane: SketchRenderPlane) -> SketchClickStrokes {
    SketchClickStrokes {
        plane,
        result: None,
        skipped: Vec::new(),
        fill: Vec::new(),
        markers: Vec::new(),
        used: Default::default(),
        hovered: Default::default(),
        hovered_axis: None,
        selected: Default::default(),
        lines: Default::default(),
        handle_ends: Default::default(),
    }
}

/// The preview of the open pattern tool, and the copies that all patterns leave out.
fn open_pattern(
    command: Option<(&str, &PanelValues)>,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
) -> (PatternPreview, Vec<Copies>) {
    let tool = command.and_then(|(id, values)| Some((tool_kind(id)?, values)));
    let Some((kind, values)) = tool.filter(|(kind, _)| is_pattern(*kind)) else {
        return (PatternPreview::default(), skipped_copies(sketch, None));
    };
    let recipe = SketchToolRecipe::from_values(kind, values);
    let mut pattern = pattern_preview(&recipe, sketch, parameters);
    let mut skipped = skipped_copies(sketch, edited_pattern(&recipe));
    skipped.extend(pattern.skipped.take());
    (pattern, skipped)
}

/// The axes that the relations hold, and the segments and handles of splines.
fn selected_lines(
    sketch: &Sketch2D,
    relations: &[u64],
    parts: &[(SketchEntityId, usize)],
) -> Vec<[[f64; 2]; 2]> {
    let parts = parts.iter();
    let parts = parts.filter_map(|part| sketch.spline_part_line(*part));
    held_axes(sketch, relations)
        .into_iter()
        .chain(parts)
        .collect()
}

/// A handle has a marker at its two ends, and the segment of a polygon ends at vertices.
fn handle_ends(sketch: &Sketch2D, parts: &[(SketchEntityId, usize)]) -> Vec<[f64; 2]> {
    let is_handle = |(spline, _): &&(_, _)| sketch.fit_spline_info(*spline).is_some();
    let handles = parts.iter().filter(is_handle);
    let lines = handles.filter_map(|part| sketch.spline_part_line(*part));
    lines.flatten().collect()
}

fn held_axes(sketch: &Sketch2D, relations: &[u64]) -> Vec<[[f64; 2]; 2]> {
    relations
        .iter()
        .filter_map(|id| held_axis(sketch, SketchConstraintId(*id)))
        .collect()
}

fn preview_result(
    command: Option<(&str, &PanelValues)>,
    pick: Option<&ToolPick>,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
    session: &SketchWireSession,
    sketch_id: u64,
) -> Option<Shape> {
    let (id, values) = command?;
    // The values give the copies of a pattern, and not the pointer.
    let kind = tool_kind(id).filter(|kind| !is_pattern(*kind))?;
    let recipe = recipe_at_pointer(kind, values, pick, (sketch, parameters))?;
    let inference = LineInference::of(session, sketch_id).ok()?;
    shape_of(&recipe, sketch, parameters, inference)
        .ok()
        .flatten()
}

/// The typed angle gives the shape after the center of Rotate, and the equations give their curve,
/// and not the pointer.
fn recipe_at_pointer(
    kind: SketchToolKind,
    values: &PanelValues,
    pick: Option<&ToolPick>,
    (sketch, parameters): (&Sketch2D, &ParameterSheet),
) -> Option<SketchToolRecipe> {
    let before = SketchToolRecipe::from_values(kind, values);
    if has_center(&before) || kind == SketchToolKind::EquationCurve {
        return Some(before);
    }
    let after = recipe_after(kind, values, pick?);
    let repeats = repeats_spline_point(&after, sketch, parameters);
    Some(if repeats { before } else { after })
}

/// The pointer stays on the last point of a spline after each click. No curve goes through the same
/// point two times in sequence, thus the preview then has only the points of the clicks (#4430).
fn repeats_spline_point(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
) -> bool {
    if recipe.kind != SketchToolKind::Spline {
        return false;
    }
    let points = recipe.resolve_points(sketch, parameters);
    points.is_ok_and(|points| matches!(&points[..], [.., last, now] if last.at == now.at))
}

/// The entity of the pick at the cursor; a free place has none.
fn entity_below(pick: &ToolPick, sketch: &Sketch2D) -> Option<SketchEntityId> {
    let ToolPick::Entity { id, .. } = pick else {
        return None;
    };
    picked_entity(id).filter(|id| sketch.read_index().entity_ids().contains(id))
}

/// The complete major axis of the ellipse `id`, when the relation command takes a direction from
/// it. The user must see which line the relation turns (vertical-10, horizontal-10).
fn taken_axis(
    command: Option<(&str, &PanelValues)>,
    id: SketchEntityId,
    sketch: &Sketch2D,
) -> Option<[[f64; 2]; 2]> {
    let (command, _) = command?;
    let mut kinds = AXIS_RELATIONS.iter();
    kinds.find(|kind| constraint_meta(**kind).command_id == command)?;
    let [center, end] = half_axis(sketch, id, true)?;
    Some([[0, 1].map(|axis| 2.0 * center[axis] - end[axis]), end])
}

/// The picked entities, with their sketch. An edited pattern makes its copies again, thus the old
/// ones are not there.
fn used_preview_entities(
    command: Option<(&str, &PanelValues)>,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
) -> (Sketch2D, Vec<SketchEntityId>) {
    let tool = command.and_then(|(id, values)| Some((tool_kind(id)?, values)));
    let sketch = tool.map_or(Cow::Borrowed(sketch), |(kind, values)| {
        SketchToolSlice::new(kind).without_edited_pattern(values, sketch)
    });
    let mut used = command.map_or_else(Vec::new, |(_, values)| held_by(values));
    let replaced = replaced_by_preview(tool, parameters);
    // The end of a line is no entity of the public order, but the user can pick it (symmetric:164).
    let index = sketch.read_index();
    used.retain(|id| !replaced.contains(&id.0) && index.entity(*id).is_ok());
    used.sort_unstable_by_key(|id| id.0);
    used.dedup();
    (sketch.into_owned(), used)
}

fn replaced_by_preview(
    tool: Option<(SketchToolKind, &PanelValues)>,
    parameters: &ParameterSheet,
) -> Vec<u64> {
    tool.map_or_else(Vec::new, |(kind, values)| {
        SketchToolSlice::new(kind).replaced_sources(values, parameters)
    })
}

fn tool_kind(command: &str) -> Option<SketchToolKind> {
    let mut kinds = SketchToolKind::ALL.iter().copied();
    kinds.find(|kind| {
        let descriptor = SketchToolSlice::new(*kind).command_descriptor();
        descriptor
            .into_option()
            .is_some_and(|found| found.id == command)
    })
}

/// Give the pick to a copy of the tool, thus the preview and the click have one path.
pub(super) fn recipe_after(
    kind: SketchToolKind,
    values: &PanelValues,
    pick: &ToolPick,
) -> SketchToolRecipe {
    let mut tool = SketchInteractiveTool::new(kind, ToolLaunchMode::Create);
    tool.recipe = SketchToolRecipe::from_values(kind, values);
    let _refused_pick_changes_nothing = tool.on_viewport_pick(pick.clone());
    tool.recipe
}

fn shape_of(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
    inference: Option<LineInference>,
) -> Result<Option<Shape>, DomainError> {
    if let Some(arc) = continued_arc(recipe) {
        return shape_of(&arc, sketch, parameters, inference);
    }
    let points = recipe.resolve_points(sketch, parameters)?;
    if missing_picks(recipe).is_some() {
        return guide_line(recipe, &points);
    }
    match recipe.kind {
        SketchToolKind::EquationCurve => Ok(equation_preview(recipe, parameters)),
        kind if uses_contract(kind) => Ok(None),
        _ => align_preview_points(recipe, sketch, points, parameters, inference)
            .and_then(|points| complete_shape(recipe, sketch, points, parameters)),
    }
}

fn align_preview_points(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    points: Vec<ToolPoint>,
    parameters: &ParameterSheet,
    inference: Option<LineInference>,
) -> Result<Vec<ToolPoint>, DomainError> {
    let Some(inference) = inference.filter(|_| draws_lines(recipe)) else {
        return Ok(points);
    };
    let aligned = inference.align(sketch, points, parameters.units());
    Ok(aligned.map_err(|cause| cause.into_domain_error())?.points)
}

fn complete_shape(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    points: Vec<ToolPoint>,
    parameters: &ParameterSheet,
) -> Result<Option<Shape>, DomainError> {
    if let Some(source) = previewed_source(recipe, sketch, parameters) {
        return Ok(Some((sketch.clone(), source)));
    }
    if draws_shape(recipe) {
        let mut shape = placement(recipe, points, parameters)?;
        shape.picked_points.clear();
        return own_sketch(recipe, &shape).map(Some);
    }
    changed_copy(recipe, sketch, parameters).map(Some)
}

/// A tool that needs more points shows the points that it has.
fn guide_line(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
) -> Result<Option<Shape>, DomainError> {
    if points.len() < 2 {
        return Ok(None);
    }
    let points: Vec<[f64; 2]> = points.iter().map(|point| point.at).collect();
    let line = SketchPlacementRecipe::line_chain(&points, false)
        .map_err(|cause| cause.into_domain_error())?;
    own_sketch(recipe, &line).map(Some)
}

fn own_sketch(
    recipe: &SketchToolRecipe,
    shape: &SketchPlacementRecipe,
) -> Result<Shape, DomainError> {
    placement_geometry(shape, Default::default()).map_err(|cause| recipe.refused(&cause))
}

pub(super) fn changed_copy(
    recipe: &SketchToolRecipe,
    sketch: &Sketch2D,
    parameters: &ParameterSheet,
) -> Result<Shape, DomainError> {
    let mut copy = sketch.clone();
    let mut ids = RecipeIdAllocator::default();
    // The copy is not saved; its new entities only need identities that the sketch does not use.
    let used = sketch.read_index().entity_ids().iter().map(|id| id.0).max();
    ids.reserve_through(used.unwrap_or_default());
    let mut context = SketchEvalContext {
        sketch: &mut copy,
        parameters,
        ids: &mut ids,
        inference: None,
        fillet_anchor: None,
    };
    let changed = edit_sketch(recipe, &mut context)?.entities;
    Ok((with_kept_dimensions(recipe, copy, parameters), changed))
}

/// Scale with dimensions that keep their values puts the geometry where these permit it, thus the
/// preview has that place also (scale-20). Without a solution, Apply tells the reason.
fn with_kept_dimensions(
    recipe: &SketchToolRecipe,
    scaled: Sketch2D,
    parameters: &ParameterSheet,
) -> Sketch2D {
    if recipe.kind != SketchToolKind::Scale || !keeps_dimensions(recipe) {
        return scaled;
    }
    match scaled.solve(parameters, SolveOptions::default(), || false) {
        Ok(solved) if solved.numerical().termination == SolveTermination::Converged => {
            solved.into_candidate()
        }
        _ => scaled,
    }
}

/// The entities in all selections of a tool or of a constraint.
fn held_by(values: &PanelValues) -> Vec<SketchEntityId> {
    let picks = values.iter().filter_map(|(id, value)| match value {
        // The finished segments of a line chain are not picks of the next segment.
        PanelValue::Selection(picks) if id != CHAIN => Some(picks),
        _ => None,
    });
    picks
        .flatten()
        .filter_map(|pick| picked_entity(pick))
        .collect()
}

/// The entity of `"id"`, `"id@x,y"`, or `"#id"`; a free point has none.
pub(super) fn picked_entity(pick: &str) -> Option<SketchEntityId> {
    let pick = pick.strip_prefix(TANGENT_ARC).unwrap_or(pick);
    let id = pick.split_once('@').map_or(pick, |(id, _)| id);
    let id = id.strip_prefix('#').unwrap_or(id);
    id.parse().ok().map(SketchEntityId)
}
