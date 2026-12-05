// SPDX-License-Identifier: GPL-2.0-only
use crate::encode;
mod add_constraint;
mod add_dimension;
pub(crate) mod add_entity;
mod auto_dimension;
mod block_color;
mod block_definitions;
mod block_explode;
mod block_placement;
mod constraint_glyphs;
mod constraints;
mod coordinates;
mod copy_to;
pub(crate) mod create;
mod delete;
mod delete_constraint;
mod delete_dimension;
mod dimensions;
mod drive_dimension;
mod entities;
mod entity_format;
pub(crate) mod ext_state;
mod image;
mod indices;
pub(crate) mod inspection;
mod move_dimension;
pub(crate) mod offset;
pub(crate) mod owner;
mod pattern;
pub(crate) mod profiles;
pub(crate) mod project;
mod project_body;
pub(crate) mod project_silhouette;
mod properties;
mod references;
pub(crate) mod region_properties;
mod spline_handle;
mod text;
mod transform;
use oblikovati_api::{Error, wire::*};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketchRecompute},
    history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{
    SketchSolveProjectionInput, TransactionObserver, files::FileWorkspace,
    workspace::SessionCommands, workspace::WorkspaceObserver,
};
use oblikovati_solve::{
    diagnostics::{ConstraintStatus, ConstraintStructure},
    nonlinear::{NonlinearResult, SolveTermination},
};

/// Geometry commands require a part or assembly; inference preferences use the workspace owner.
pub const SKETCH_COMMAND_METHODS: [&str; 44] = [
    METHOD_SKETCH_AUTO_DIMENSION,
    METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
    METHOD_SKETCH_ADD_BLOCK_INSTANCE,
    METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
    METHOD_SKETCH_SET_ENTITY_FORMAT,
    METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR,
    METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR,
    METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
    METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
    METHOD_SKETCH_CREATE,
    METHOD_SKETCH_EDIT,
    METHOD_SKETCH_EXIT_EDIT,
    METHOD_SKETCH_COPY_TO,
    METHOD_SKETCH_ADD_FILL_REGION,
    METHOD_SKETCH_PLAN_MOVE,
    METHOD_SKETCH_COMMIT_MOVE,
    METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_SET_FORMAT_MODES,
    METHOD_SKETCH_PROJECT,
    METHOD_SKETCH_PROJECT_CUT_EDGES,
    METHOD_SKETCH_PROJECT_SILHOUETTE,
    METHOD_SKETCH_SET_TEXT_FONT,
    METHOD_SKETCH_SET_PROPERTY,
    METHOD_SKETCH_SET_INFERENCE_OPTIONS,
    METHOD_SKETCH_SET_INFERENCE_SCOPE,
    METHOD_SKETCH_SOLVE,
    METHOD_SKETCH_DELETE,
    METHOD_SKETCH_TRANSFORM,
    METHOD_SKETCH_ADD_PATTERN,
    METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_ADD_IMAGE,
    METHOD_SKETCH_RECTANGLE,
    METHOD_SKETCH_OFFSET,
    METHOD_SKETCH_ADD_TEXT,
    METHOD_SKETCH_EDIT_TEXT,
    METHOD_SKETCH_ADD_CONSTRAINT,
    METHOD_SKETCH_DELETE_CONSTRAINT,
    METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    METHOD_SKETCH_DELETE_DIMENSION,
    METHOD_SKETCH_MOVE_DIMENSION,
    METHOD_SKETCH_DRIVE_DIMENSION,
    METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_SET_SPLINE_HANDLE,
];
/// Read-only sketch queries use one current owner and the canonical API DTOs.
pub const SKETCH_QUERY_METHODS: [&str; 19] = [
    METHOD_SKETCH_GET_INFERENCE_SCOPE,
    METHOD_SKETCH_GET_ENTITY_FORMAT,
    METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_GET_FORMAT_MODES,
    METHOD_SKETCH_DEPENDENTS,
    METHOD_SKETCH_REGION_PROPERTIES,
    METHOD_SKETCH_BLOCK_DEFINITION_LIST,
    METHOD_SKETCH_LIST_BLOCK_INSTANCES,
    METHOD_SKETCH_LIST,
    METHOD_SKETCH_GET,
    METHOD_SKETCH_CONSTRAINTS,
    METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_DIMENSIONS,
    METHOD_SKETCH_CONSTRAINT_STATUS,
    METHOD_SKETCH_ENTITIES,
    METHOD_SKETCH_PROFILES,
    METHOD_SKETCH_GET_TEXT,
    METHOD_SKETCH_REFERENCE_KEY,
    METHOD_SKETCH_RESOLVE_REFERENCE,
];
pub(super) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
    editing: Option<(u64, DocumentSketchId)>,
) -> Result<Vec<u8>, Error> {
    if method == METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY {
        return constraint_glyphs::query(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_GET_ENTITY_FORMAT {
        return entity_format::query(files, crate::decode(method, request)?, editing);
    }
    if method == METHOD_SKETCH_GET_INFERENCE_SCOPE {
        owner::active_sketch_host(files)?;
        return crate::sketch_scope::query(files.workspace(), crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_BLOCK_DEFINITION_LIST {
        return block_definitions::list(files);
    }
    if method == METHOD_SKETCH_LIST_BLOCK_INSTANCES {
        return block_definitions::list_instances(files, crate::decode(method, request)?);
    }
    if [METHOD_SKETCH_LIST, METHOD_SKETCH_GET].contains(&method) {
        return inspection::query(files, method, request, editing);
    }
    if method == METHOD_SKETCH_DIMENSIONS {
        return dimensions::query(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_CONSTRAINTS {
        return constraints::query(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_CONSTRAINT_STATUS {
        return constraint_status(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_ENTITIES {
        return entities::query(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_GET_TEXT {
        return text::get(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_DEPENDENTS {
        return copy_to::dependents(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_REGION_PROPERTIES {
        return region_properties::query(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_GET_CUSTOM_LINE_TYPE {
        let _ = active_sketch(
            files,
            crate::decode::<SketchArgs>(method, request)?.sketch_index,
        )?;
        return encode(&SketchCustomLineTypeResult::default());
    }
    if method == METHOD_SKETCH_GET_FORMAT_MODES {
        return encode(&SketchFormatModesView::default());
    }
    references::query(files, method, request)
}

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
    editing: Option<(u64, DocumentSketchId)>,
) -> Result<Vec<u8>, Error> {
    if method == METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY {
        return constraint_glyphs::set_one(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY {
        return constraint_glyphs::set_all(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR {
        return block_color::definition(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR {
        return block_color::instance(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_SET_ENTITY_FORMAT {
        return entity_format::apply(files, crate::decode(method, request)?, editing);
    }
    if method == METHOD_SKETCH_SET_INFERENCE_SCOPE {
        owner::active_sketch_host(files)?;
        let (document, sketch, candidates, reply) =
            crate::sketch_scope::prepare(files.workspace(), crate::decode(method, request)?)?;
        files
            .commands(document)
            .map_err(api_error)?
            .set_sketch_inference_scope(sketch, candidates.mode().clone(), candidates.selected())
            .map_err(api_error)?;
        return Ok(reply);
    }
    if method == METHOD_SKETCH_ADD_BLOCK_INSTANCE {
        return block_placement::apply(files, crate::decode(method, request)?);
    }
    if method == METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE {
        return block_explode::apply(files, crate::decode(method, request)?);
    }
    if [
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
        METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
    ]
    .contains(&method)
    {
        return block_definitions::apply(files, method, request);
    }
    if method == METHOD_SKETCH_SET_PROPERTY {
        return properties::apply(files, crate::decode(method, request)?, editing);
    }
    if method == METHOD_SKETCH_SET_INFERENCE_OPTIONS {
        return files
            .set_sketch_inference_options_projected(
                &crate::decode(method, request)?,
                crate::sketch_inference::inference_reply,
            )
            .map_err(api_error);
    }
    apply_geometry_command(files, method, request)
}
fn apply_geometry_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH_SET_SPLINE_HANDLE => {
            spline_handle::apply(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_TRANSFORM => transform::apply(files, crate::decode(method, request)?),
        METHOD_SKETCH_ADD_PATTERN => pattern::apply(files, crate::decode(method, request)?),
        METHOD_SKETCH_ADD_ENTITY => {
            add_entity::apply(files, crate::decode(method, request)?, None, None)
        }
        METHOD_SKETCH_ADD_IMAGE => image::add(files, crate::decode(method, request)?),
        METHOD_SKETCH_ADD_TEXT => text::add(files, crate::decode(method, request)?),
        METHOD_SKETCH_EDIT_TEXT => text::edit(files, crate::decode(method, request)?),
        METHOD_SKETCH_SET_TEXT_FONT => {
            copy_to::set_text_font(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_EDIT => copy_to::set_edit(files, crate::decode(method, request)?, true),
        METHOD_SKETCH_EXIT_EDIT => copy_to::set_edit(files, crate::decode(method, request)?, false),
        METHOD_SKETCH_COPY_TO => copy_to::copy_to(files, crate::decode(method, request)?),
        METHOD_SKETCH_PROJECT => project::project(files, crate::decode(method, request)?),
        METHOD_SKETCH_PROJECT_CUT_EDGES => {
            project::project_cut_edges(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_PROJECT_SILHOUETTE => {
            project::project_silhouette(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY => {
            add_entity::apply(files, crate::decode(method, request)?, None, None)
        }
        METHOD_SKETCH_ADD_CONSTRAINT => {
            add_constraint::apply(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_DELETE_CONSTRAINT => {
            delete_constraint::apply(files, crate::decode(method, request)?)
        }
        _ => apply_dimension_command(files, method, request),
    }
}
fn apply_dimension_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH_ADD_DIMENSION => add_dimension::apply(files, crate::decode(method, request)?),
        METHOD_SKETCH_DRIVE_DIMENSION => {
            drive_dimension::apply(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_MOVE_DIMENSION => {
            move_dimension::apply(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_DELETE_DIMENSION => {
            delete_dimension::apply(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH_AUTO_DIMENSION => {
            auto_dimension::apply(files, crate::decode(method, request)?)
        }
        _ => apply_sketch_owner_command(files, method, request),
    }
}
pub(crate) fn solve_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    use oblikovati_model::document_sketch::{PlacedSketchHealth, SketchEvaluation};

    let request: SketchArgs = crate::decode(METHOD_SKETCH_SOLVE, request)?;
    let document = owner::active_sketch_host(files)?;
    let sketch = {
        let session = files.workspace().session(document).map_err(api_error)?;
        let snapshot = session.snapshot();
        let sketch = sketch_at(snapshot, request.sketch_index)?;
        if session.sketch_solve_options() == oblikovati_solve::nonlinear::SolveOptions::default()
            && let Ok(PlacedSketchHealth::Current(SketchEvaluation::Numerical(report))) =
                snapshot.document_sketch_health(sketch)
            && report.termination == SolveTermination::Converged
        {
            return encode(&solve_result_from_structure(
                report.termination,
                &report.structure,
                request.sketch_index,
            )?);
        }
        sketch
    };
    let mut commands = files.commands(document).map_err(api_error)?;
    solve(&mut commands, sketch, request.sketch_index)
}
fn apply_sketch_owner_command<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if method == METHOD_SKETCH_SOLVE {
        return solve_command(files, request);
    }
    let request: SketchArgs = crate::decode(method, request)?;
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    dispatch_sketch(&mut commands, method, sketch, request.sketch_index)
}
fn dispatch_sketch<O: TransactionObserver>(
    commands: &mut SessionCommands<'_, O>,
    method: &str,
    sketch: DocumentSketchId,
    index: i64,
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH_SOLVE => solve(commands, sketch, index),
        METHOD_SKETCH_DELETE => delete::apply(commands, sketch),
        _ => Err(Error(format!(
            "sketch command {method:?}: expected one of {SKETCH_COMMAND_METHODS:?}"
        ))),
    }
}
fn solve<O: TransactionObserver>(
    commands: &mut SessionCommands<'_, O>,
    sketch: DocumentSketchId,
    index: i64,
) -> Result<Vec<u8>, Error> {
    commands
        .solve_sketch_projected(sketch, || false, |report| solve_reply(report, index))
        .map_err(api_error)?
}
pub(super) fn constraint_status<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: SketchArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let structure = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .analyze_sketch(sketch)
        .map_err(api_error)?;
    encode(&constraint_reply(&structure)?)
}
fn active_sketch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    index: i64,
) -> Result<(u64, DocumentSketchId), Error> {
    let document = owner::active_sketch_host(files)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    Ok((document, sketch_at(snapshot, index)?))
}
pub(crate) fn sketch_at(
    snapshot: &DocumentSnapshot,
    index: i64,
) -> Result<DocumentSketchId, Error> {
    let sketches = snapshot.sketches.sketches();
    usize::try_from(index)
        .ok()
        .and_then(|position| sketches.get(position))
        .map(|sketch| sketch.id())
        .ok_or_else(|| {
            Error(format!(
                "sketch index {index}: expected an ordered index in 0..{}",
                sketches.len()
            ))
        })
}
fn solve_reply(
    report: SketchSolveProjectionInput<'_>,
    index: i64,
) -> Result<Result<Vec<u8>, Error>, Error> {
    let report = report.map_err(api_error)?;
    if report.cancelled {
        return Err(Error(format!(
            "sketch {index} solve cancelled: expected a completed solve before response adoption"
        )));
    }
    let selected = selected_report(report, index)?;
    let outcome = match &selected.result {
        Ok(outcome) => outcome,
        // A local failure still records health; failure to encode a success discards the candidate (#3733).
        Err(cause) => return Ok(Err(api_error(cause))),
    };
    encode(&solve_result(outcome.numerical(), index)?).map(Ok)
}
fn selected_report(
    report: &DocumentSketchRecompute,
    index: i64,
) -> Result<&oblikovati_model::document_sketch::DocumentSketchSolveReport, Error> {
    report.reports.first().ok_or_else(|| {
        Error(format!(
            "sketch {index} solve report {report:?}: expected one completed selected solve"
        ))
    })
}
fn solve_result(numerical: &NonlinearResult, index: i64) -> Result<SolveSketchResult, Error> {
    solve_result_from_structure(numerical.termination, &numerical.structure, index)
}
fn solve_result_from_structure(
    termination: SolveTermination,
    structure: &ConstraintStructure,
    index: i64,
) -> Result<SolveSketchResult, Error> {
    let converged = termination == SolveTermination::Converged;
    Ok(SolveSketchResult {
        sketch_index: index,
        dof: wire_count(structure.degrees_of_freedom)?,
        status: wire_status(structure.status).into(),
        converged,
        healthy: converged && structure.status != ConstraintStatus::OverConstrained,
    })
}
fn constraint_reply(structure: &ConstraintStructure) -> Result<ConstraintStatusResult, Error> {
    Ok(ConstraintStatusResult {
        status: wire_status(structure.status).into(),
        dof: wire_count(structure.degrees_of_freedom)?,
        variables: wire_count(structure.variables)?,
        equations: wire_count(structure.equations)?,
        redundant: wire_count(structure.redundant_equations)?,
    })
}
fn wire_status(status: ConstraintStatus) -> &'static str {
    match status {
        ConstraintStatus::WellConstrained => "well",
        ConstraintStatus::UnderConstrained => "under",
        ConstraintStatus::OverConstrained => "over",
    }
}
fn wire_count(count: usize) -> Result<i64, Error> {
    i64::try_from(count).map_err(|_| {
        Error(format!(
            "sketch structural count {count}: expected a nonnegative i64"
        ))
    })
}
fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}

#[cfg(test)]
mod tests;
