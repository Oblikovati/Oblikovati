// SPDX-License-Identifier: GPL-2.0-only
//! Commit of the 2D sketch tools and constraints of the Command Window (#4307, #4308).
//!
//! A tool always works on the sketch that the user edits and on the entities that the user
//! selected. Each commit is one undo step, and a refused commit makes none.

use crate::{
    host::{sketch_rotate_dimensions::turned_dimension_updates, sketch_stretch::stretch},
    open_document::OpenDocument,
    types::WorkspaceError,
    workspace_sketch_blocks::group_block,
    workspace_sketch_chamfer::add_tool_sizes,
    workspace_sketch_choice::RefusedDimension,
    workspace_sketch_fillet::{note_fillet, sketch_session},
    workspace_sketch_pattern::place_pattern,
    workspace_sketch_reports::{region_report, report_problems, target_sketch},
    workspace_state::WorkspaceState,
};
use oblikovati_api::{
    types::{
        GEO_CONSTRAINT_FIX, GEO_CONSTRAINT_GROUND, GEO_CONSTRAINT_SMOOTH, GEO_CONSTRAINT_SYMMETRY,
        OVER_CONSTRAINED_PROMPT, OverConstrainedDimensionBehavior, SketchMoveDimensionPolicy,
    },
    wire::{
        AddConstraintArgs, AddConstraintResult, AddDimensionArgs, METHOD_SKETCH_ADD_CONSTRAINT,
        METHOD_SKETCH_ADD_DIMENSION,
    },
};
use oblikovati_command_core::{CommandSlice, PanelValue, SketchDimensionLabel};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{
    DocumentSketchId, SketchConstraintKind, SketchConstraintSlice, SketchToolKind, SketchToolSlice,
    SketchWireSession,
};
use std::collections::BTreeMap;

pub(crate) type PanelValues = BTreeMap<String, PanelValue>;

/// Commit `command_id` when it is a 2D sketch tool or constraint.
pub(crate) fn try_commit(
    state: &mut WorkspaceState,
    document: DocumentId,
    command_id: &str,
    values: &PanelValues,
) -> Option<Result<String, WorkspaceError>> {
    let usual = state.sketch_settings_of(document).over_constrained_behavior;
    let committed = commit_with(state, document, (command_id, values), usual)?;
    let choice = committed.as_ref().is_err_and(|cause| {
        usual == OVER_CONSTRAINED_PROMPT
            && PartDocument::refuses_over_constraint(&cause.to_string())
    });
    state.session_scalars.sketch.refused_dimension = choice.then(|| RefusedDimension {
        document,
        command: command_id.to_owned(),
        values: values.clone(),
    });
    Some(committed)
}

/// Commit a tool or constraint. `over_constrained` says what a dimension becomes that
/// over-constrains the sketch.
pub(crate) fn commit_with(
    state: &mut WorkspaceState,
    document: DocumentId,
    (command_id, values): (&str, &PanelValues),
    over_constrained: OverConstrainedDimensionBehavior,
) -> Option<Result<String, WorkspaceError>> {
    if let Some(tool) = tool_of(command_id) {
        return Some(commit_tool(
            state,
            document,
            (tool, values),
            over_constrained,
        ));
    }
    constraint_of(command_id)
        .map(|slice| commit_constraint(state, document, (slice, values), over_constrained))
}

/// The relation or dimension tool with this command.
pub(crate) fn constraint_of(command_id: &str) -> Option<SketchConstraintSlice> {
    let mut constraints = SketchConstraintKind::ALL
        .iter()
        .map(|kind| SketchConstraintSlice::new(*kind));
    constraints.find(|slice| has_id(slice, command_id))
}

/// Commit `command_id` in an assembly, on the part that borrows its sketches (#4428).
pub(crate) fn try_commit_in_assembly(
    state: &mut WorkspaceState,
    document: DocumentId,
    command_id: &str,
    values: &PanelValues,
) -> Option<Result<String, WorkspaceError>> {
    let mut constraints = SketchConstraintKind::ALL.iter();
    let is_sketch_command = tool_of(command_id).is_some()
        || constraints.any(|kind| has_id(&SketchConstraintSlice::new(*kind), command_id));
    if !is_sketch_command {
        return None;
    }
    let done = state.on_sketch_owner(document, |state| {
        try_commit(state, document, command_id, values)
    });
    done.unwrap_or_else(|cause| Some(Err(cause)))
}

/// The 2D sketch tool with this command.
pub(crate) fn tool_of(command_id: &str) -> Option<SketchToolSlice> {
    let mut tools = SketchToolKind::ALL
        .iter()
        .map(|kind| SketchToolSlice::new(*kind));
    tools.find(|tool| has_id(tool, command_id))
}

fn has_id(slice: &impl CommandSlice, command_id: &str) -> bool {
    let descriptor = slice.command_descriptor().into_option();
    descriptor.is_some_and(|descriptor| descriptor.id == command_id)
}

/// The sketch that the user edits.
pub(crate) fn edited_sketch(
    state: &WorkspaceState,
    document: DocumentId,
) -> Result<DocumentSketchId, WorkspaceError> {
    let sessions = &state.session_scalars.sketch.sketch_wire_sessions;
    let edited = sessions
        .get(&document)
        .and_then(|session| session.edited_sketch());
    edited.map(DocumentSketchId).ok_or_else(|| {
        WorkspaceError::Invalid(format!(
            "sketch tool in document {document:?}: expected an open sketch; edit a sketch first"
        ))
    })
}

/// The session of the document with the sketch settings that the document keeps.
pub(crate) fn tool_session(
    state: &WorkspaceState,
    document: DocumentId,
) -> Result<SketchWireSession, WorkspaceError> {
    let sessions = &state.session_scalars.sketch.sketch_wire_sessions;
    let mut session = sessions.get(&document).cloned().unwrap_or_default();
    session.set_settings(state.sketch_settings_of(document));
    Ok(session)
}

pub(crate) fn sketch_error(cause: oblikovati_sketch::SketchError) -> DomainError {
    crate::workspace_tool_commit::domain_err("edited sketch", cause.to_string())
}

fn commit_tool(
    state: &mut WorkspaceState,
    document: DocumentId,
    (tool, values): (SketchToolSlice, &PanelValues),
    over_constrained: OverConstrainedDimensionBehavior,
) -> Result<String, WorkspaceError> {
    let target = (document, target_sketch(state, document, (&tool, values))?);
    let label = tool_label(&tool);
    match tool.kind() {
        SketchToolKind::Doctor => return report_problems(state, target, (&tool, values)),
        _ if tool.uses_contract() => return send_request(state, target, (&tool, values)),
        SketchToolKind::CloseLoop if leaves_loop(state, target, (&tool, values)) => {}
        SketchToolKind::CreateBlock => group_block(state, target, (&tool, values))?,
        SketchToolKind::CircularPattern => place_pattern(state, target, (&tool, values))?,
        _ => drop(place(state, target, (tool, values), over_constrained)?),
    }
    Ok(label)
}

/// The loop has no ends that the tool can join, thus a commit would only add an empty Undo step.
fn leaves_loop(
    state: &WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> bool {
    let placed = state.sketches_of(document).map(|all| all.get(sketch));
    let (Some(Ok(placed)), Some(sheet)) = (placed, state.sketch_parameters(document)) else {
        return false;
    };
    tool.leaves_loop(values, placed.geometry(), sheet)
}

/// Draw with the tool as one step of Undo; returns the entities that it made or changed.
pub(crate) fn place(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (SketchToolSlice, &PanelValues),
    over_constrained: OverConstrainedDimensionBehavior,
) -> Result<Vec<u64>, WorkspaceError> {
    let session = tool_session(state, document)?;
    let keeps_sizes = keeps_sizes_of(state, &tool);
    let ((made, kept), _) = state.edit_part(document, tool.undo_step_name(), |part| {
        let (made, mut sizes) = change(part, sketch, (tool, values, &session))?;
        sizes.retain(|_| keeps_sizes);
        let source = (&tool, values, &session);
        let kept = add_tool_sizes(part, sketch, source, (&sizes, over_constrained))?;
        Ok((made, kept))
    })?;
    sketch_session(state, document).note_chamfer(sketch.0, (&tool, values), kept);
    note_fillet(state, (document, sketch), (&tool, values), made)
}

/// The sizes of the tool become dimensions. The option is about sizes that the user types while
/// drawing; the dimensions of Auto Dimension are its result, thus they always stay (#4430).
fn keeps_sizes_of(state: &WorkspaceState, tool: &SketchToolSlice) -> bool {
    tool.kind() == SketchToolKind::AutoDimension
        || state.shell.sketch_options.create_dimensions_on_value_input
}

/// Let the contract method of the tool do its work; returns what the user sees.
fn send_request(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
) -> Result<String, WorkspaceError> {
    let session = state.require_part(document)?;
    let (part, next_change) = (session.document(), session.next_change());
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let index = part.sketches().wire_index(sketch).map_err(sketch_error)?;
    let request = tool.contract_request(index, values, placed.geometry(), part.parameters());
    let (method, body) = request?;
    let units = part.parameters().units().clone();
    let reply = dispatch(state, method, &body)?;
    name_steps(state, (document, next_change), tool);
    match tool.kind() {
        SketchToolKind::RegionProperties => region_report(&units, &reply),
        _ => Ok(tool_label(tool)),
    }
}

/// Give the undo steps from `first` on the name of the tool. The contract method names its step
/// after itself, but the user knows the tool (#4430).
fn name_steps(
    state: &mut WorkspaceState,
    (document, first): (DocumentId, u64),
    tool: &SketchToolSlice,
) {
    if let Some(OpenDocument::Part(session)) = state.documents.get_mut(&document) {
        session.name_changes_since(first, &tool.undo_step_name());
    }
}

/// The entities that the tool made or changed, and the sizes that can become dimensions.
fn change(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    (tool, values, session): (SketchToolSlice, &PanelValues, &SketchWireSession),
) -> Result<(Vec<u64>, Vec<AddDimensionArgs>), DomainError> {
    match tool.turned_dimension_policy(values) {
        Some(policy) if tool.kind() == SketchToolKind::Stretch => {
            let made = stretch(part, sketch, (tool, values), &policy)?;
            Ok((made, Vec::new()))
        }
        Some(policy) => turn(part, sketch, (tool, values, session), &policy),
        None => draw(part, sketch, tool, values, session),
    }
}

/// Do the work of the tool; returns its entities, and the typed sizes as their dimensions.
fn draw(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    tool: SketchToolSlice,
    values: &PanelValues,
    session: &SketchWireSession,
) -> Result<(Vec<u64>, Vec<AddDimensionArgs>), DomainError> {
    part.edit_sketches_and_parameters(|sketches, parameters, ids, _| {
        let placed = sketches.get(sketch).map_err(sketch_error)?;
        let mut geometry = placed.geometry().clone();
        let session = Some((session, sketch.0));
        let made = tool.edit_sketch(values, &mut geometry, parameters, ids, session)?;
        sketches
            .replace_geometry(sketch, geometry)
            .map_err(sketch_error)?;
        Ok(made)
    })
}

/// Rotate or scale, and give the dimensions their new values before the solver sees the new geometry;
/// otherwise it turns the geometry back.
fn turn(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    (tool, values, session): (SketchToolSlice, &PanelValues, &SketchWireSession),
    policy: &SketchMoveDimensionPolicy,
) -> Result<(Vec<u64>, Vec<AddDimensionArgs>), DomainError> {
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let mut turned = placed.geometry().clone();
    let made = part.edit_sketches_and_parameters(|_, parameters, ids, _| {
        let session = Some((session, sketch.0));
        tool.edit_sketch(values, &mut turned, parameters, ids, session)
    })?;
    for (name, expression) in
        turned_dimension_updates(part, &turned, (&made.0, tool.kind()), policy)?
    {
        part.set_parameter_expression(&name, &expression)?;
    }
    part.replace_sketch_geometry(sketch, turned)?;
    Ok(made)
}

fn tool_label(tool: &SketchToolSlice) -> String {
    let descriptor = tool.command_descriptor().into_option();
    descriptor.map_or_else(|| format!("{:?}", tool.kind()), |found| found.display_name)
}

pub(crate) fn dispatch(
    state: &mut WorkspaceState,
    method: &str,
    body: &serde_json::Value,
) -> Result<Vec<u8>, WorkspaceError> {
    let request = body.to_string();
    match crate::host::try_dispatch_modeling_state(state, method, request.as_bytes()) {
        Some(Ok(reply)) => Ok(reply),
        Some(Err(cause)) => Err(WorkspaceError::Invalid(cause.0)),
        None => Err(WorkspaceError::Invalid(format!(
            "sketch method {method:?}: expected a method of the modeling host"
        ))),
    }
}

fn commit_constraint(
    state: &mut WorkspaceState,
    document: DocumentId,
    (slice, values): (SketchConstraintSlice, &PanelValues),
    over_constrained: OverConstrainedDimensionBehavior,
) -> Result<String, WorkspaceError> {
    let sketch = edited_sketch(state, document)?;
    state.edit_part(document, slice.undo_step_name(), |part| {
        let values = with_midpoints(part, sketch, values)?;
        add_new_relation(part, sketch, (slice, &values), over_constrained)
    })?;
    Ok(format!("Add {:?}", slice.kind()))
}

/// Add the relation, and refuse one that repeats what the sketch already fixes.
fn add_new_relation(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    (slice, values): (SketchConstraintSlice, &PanelValues),
    over_constrained: OverConstrainedDimensionBehavior,
) -> Result<(), DomainError> {
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let index = part.sketches().wire_index(sketch).map_err(sketch_error)?;
    let (method, body) = slice.contract_request(index, values, placed.geometry())?;
    match method {
        METHOD_SKETCH_ADD_CONSTRAINT => {
            add_new_constraint(part, sketch, &decode(method, &body)?)?;
        }
        METHOD_SKETCH_ADD_DIMENSION => {
            add_new_dimension(part, sketch, &body, values, over_constrained)?;
        }
        other => return Err(unknown_relation(other)),
    }
    Ok(())
}

/// The values with a sketch point for each midpoint that the user picked.
fn with_midpoints(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    values: &PanelValues,
) -> Result<PanelValues, DomainError> {
    part.edit_sketches_and_parameters(|sketches, _, ids, _| {
        let placed = sketches.get(sketch).map_err(sketch_error)?;
        let mut geometry = placed.geometry().clone();
        let known = geometry.points().len();
        let changed = SketchConstraintSlice::with_midpoints(values, &mut geometry, ids)?;
        if geometry.points().len() > known {
            let replaced = sketches.replace_geometry(sketch, geometry);
            replaced.map_err(sketch_error)?;
        }
        Ok(changed)
    })
}

/// Add the constraint of a tool. The refusal tells when fixed geometry is the cause, because then the
/// user must select other geometry.
fn add_new_constraint(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    request: &AddConstraintArgs,
) -> Result<(), DomainError> {
    let is_fixed = has_only_fixed_geometry(part, sketch, request)?;
    match part.add_new_sketch_constraint(sketch, request) {
        Ok(_) if is_fixed && !is_useful_when_fixed(request) => Err(fixed_geometry(request)),
        Ok(_) => Ok(()),
        Err(cause) if !is_fixed || cause.to_string().contains("already exists") => Err(cause),
        Err(_) => Err(fixed_geometry(request)),
    }
}

/// Add the constraint of a program. It refuses fixed geometry as a tool does, but a constraint that
/// the sketch already has gives its index and no error.
pub(crate) fn add_program_constraint(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    request: &AddConstraintArgs,
) -> Result<AddConstraintResult, DomainError> {
    let is_fixed = has_only_fixed_geometry(part, sketch, request)? && !repeats_the_hold(request);
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let known = placed.geometry().geometric_constraints().count() as i64;
    match part.add_sketch_constraint(sketch, request) {
        Ok(reply) if is_fixed && reply.index >= known && !is_useful_when_fixed(request) => {
            Err(fixed_geometry(request))
        }
        Err(_) if is_fixed => Err(fixed_geometry(request)),
        other => other,
    }
}

/// A program often fixes the first corner of its geometry, or joins two lines there. At the origin the
/// sketch holds that point already, and what the program asks for is true (#4436).
fn repeats_the_hold(request: &AddConstraintArgs) -> bool {
    let is_fix = request.kind == GEO_CONSTRAINT_FIX.0 || request.kind == GEO_CONSTRAINT_GROUND.0;
    is_fix || matches!(request.entities.as_deref(), Some([first, second]) if first == second)
}

fn has_only_fixed_geometry(
    part: &PartDocument,
    sketch: DocumentSketchId,
    request: &AddConstraintArgs,
) -> Result<bool, DomainError> {
    let entities = request.entities.as_deref().unwrap_or_default();
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    Ok(placed.has_only_fixed_geometry(moved_by(request, entities)))
}

/// Fix does not hold the shape of a spline, thus Smooth can still say something about it. Each other
/// relation of fixed geometry changes nothing, also when the geometry satisfies it.
fn is_useful_when_fixed(request: &AddConstraintArgs) -> bool {
    request.kind == GEO_CONSTRAINT_SMOOTH.0
}

fn fixed_geometry(request: &AddConstraintArgs) -> DomainError {
    let entities = request.entities.as_deref().unwrap_or_default();
    let subject = format!("sketch constraint {:?} of {entities:?}", request.kind);
    crate::workspace_tool_commit::domain_err(&subject, FIXED_GEOMETRY)
}

/// The geometry that the relation moves. The axis of Symmetric comes last; the user compares the
/// other two with it, thus it must not move to them (symmetric-02).
fn moved_by<'a>(request: &AddConstraintArgs, entities: &'a [u64]) -> &'a [u64] {
    match entities {
        [first_two @ .., _axis] if request.kind == GEO_CONSTRAINT_SYMMETRY.0 => first_two,
        all => all,
    }
}

const FIXED_GEOMETRY: &str =
    "free geometry; a constraint cannot change reference or fixed geometry";

fn add_new_dimension(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    body: &serde_json::Value,
    values: &PanelValues,
    over_constrained: OverConstrainedDimensionBehavior,
) -> Result<(), DomainError> {
    let mut request: AddDimensionArgs = decode(METHOD_SKETCH_ADD_DIMENSION, body)?;
    if !has_typed_size(values) {
        request.expression = part.measured_dimension_source(sketch, &request)?;
    }
    part.add_tool_sketch_dimension(sketch, &request, over_constrained)?;
    Ok(())
}

/// Without a typed size, the dimension keeps the current one.
fn has_typed_size(values: &PanelValues) -> bool {
    match values.get("value") {
        Some(PanelValue::Expression(typed) | PanelValue::Text(typed)) => !typed.trim().is_empty(),
        _ => false,
    }
}

/// The label of the dimension that a click at `place` would make with `values`.
pub(crate) fn preview_dimension(
    part: &PartDocument,
    sketch: DocumentSketchId,
    (mut values, place): (PanelValues, [f64; 2]),
) -> Result<SketchDimensionLabel, DomainError> {
    SketchConstraintSlice::place_dimension_text(&mut values, place);
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let (method, body) = slice.contract_request(sketch.0 as i64, &values, placed.geometry())?;
    part.sketch_dimension_preview(sketch, &decode(method, &body)?)
}

fn unknown_relation(method: &str) -> DomainError {
    let expected = format!("{METHOD_SKETCH_ADD_CONSTRAINT} or {METHOD_SKETCH_ADD_DIMENSION}");
    crate::workspace_tool_commit::domain_err(method, expected)
}

fn decode<T: serde::de::DeserializeOwned>(
    method: &str,
    body: &serde_json::Value,
) -> Result<T, DomainError> {
    serde_json::from_value(body.clone())
        .map_err(|cause| crate::workspace_tool_commit::domain_err(method, cause.to_string()))
}
