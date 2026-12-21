// SPDX-License-Identifier: GPL-2.0-only
//! Lifecycle, inspection, property, solve, and reference-key handlers for `sketch3d.*`.

use super::*;
use oblikovati_api::json::EmptyObject;
use oblikovati_model::spatial_sketch::SpatialSketch;

pub(super) fn create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: CreateSketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Create 3D Sketch",
            |snapshot, ids| {
                let sketch_id = ids.allocate_sketch().map_err(api_error)?;
                let index = snapshot.sketches.spatial_sketches().len();
                let name = if request.name.trim().is_empty() {
                    format!("3D Sketch{}", index + 1)
                } else {
                    request.name.clone()
                };
                let sketch = SpatialSketch::new(sketch_id, Some(name), Vec::new(), Vec::new())
                    .map_err(Error)?;
                snapshot.sketches.add_spatial(sketch).map_err(api_error)?;
                wire_count(index)
            },
            |_snapshot, sketch_index| encode(&CreateSketch3DResult { sketch_index }),
        )
        .map_err(api_error)
}

pub(super) fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if !request.is_empty() {
        let _: EmptyObject = crate::decode(METHOD_SKETCH3_D_LIST, request)?;
    }
    let document = active_host(files)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let sketches = snapshot
        .sketches
        .spatial_sketches()
        .iter()
        .enumerate()
        .map(|(index, sketch)| sketch_info(index, sketch))
        .collect::<Result<Vec<_>, _>>()?;
    encode(&ListSketches3DResult {
        sketches: Some(sketches),
    })
}

pub(super) fn get<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = active_spatial_sketch(files, request.sketch_index)?;
    let index = usize::try_from(request.sketch_index).map_err(|_| {
        Error(format!(
            "3D sketch index {} out of range",
            request.sketch_index
        ))
    })?;
    encode(&sketch_info(index, sketch)?)
}

pub(super) fn delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Delete 3D Sketch",
            |snapshot, _ids| {
                let id = spatial_at(snapshot, request.sketch_index)?.id();
                snapshot.sketches.remove_spatial(id).map_err(api_error)?;
                Ok(())
            },
            |_snapshot, ()| encode(&OKResult { ok: true }),
        )
        .map_err(api_error)
}

pub(super) fn set_edit<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
    editing: bool,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Toggle 3D Sketch Edit",
            |snapshot, _ids| apply_edit_flag(snapshot, request.sketch_index, editing),
            |_, ()| {
                encode(&EditSketch3DResult {
                    sketch_index: request.sketch_index,
                    editing,
                })
            },
        )
        .map_err(api_error)
}

fn apply_edit_flag(
    snapshot: &mut DocumentSnapshot,
    sketch_index: i64,
    editing: bool,
) -> Result<(), Error> {
    let target_id = spatial_at(snapshot, sketch_index)?.id();
    let all: Vec<SpatialSketch> = snapshot.sketches.spatial_sketches().to_vec();
    for s in all {
        let next = if s.id() == target_id {
            editing
        } else if editing {
            false
        } else {
            continue;
        };
        if s.editing() != next {
            let mut r = s.recipe();
            r.editing = next;
            let updated = SpatialSketch::from_recipe(&r).map_err(Error)?;
            snapshot
                .sketches
                .replace_spatial(updated)
                .map_err(api_error)?;
        }
    }
    Ok(())
}

pub(super) fn set_property<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: SetSketch3DPropertyArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Edit 3D Sketch Property",
            |snapshot, _ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?.clone();
                let updated = match request.property.as_str() {
                    "name" => sketch.with_name(Some(request.value.clone())),
                    "visible" => {
                        let visible = parse_bool(&request.property, &request.value)?;
                        sketch.with_visible(visible)
                    }
                    "dimensionsVisible" | "deferUpdates" => {
                        let _ = parse_bool(&request.property, &request.value)?;
                        sketch
                    }
                    "color" => sketch,
                    other => {
                        return Err(Error(format!(
                            "sketch3d.setProperty: unknown property {other:?} (want name|visible|dimensionsVisible|color|deferUpdates)"
                        )));
                    }
                };
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(request.sketch_index)
            },
            |snapshot, sketch_index| {
                let sketch = spatial_at(snapshot, sketch_index)?;
                let index = usize::try_from(sketch_index).map_err(|_| {
                    Error(format!("3D sketch index {sketch_index} out of range"))
                })?;
                encode(&sketch_info(index, sketch)?)
            },
        )
        .map_err(api_error)
}

fn parse_bool(property: &str, value: &str) -> Result<bool, Error> {
    value.parse::<bool>().map_err(|_| {
        Error(format!(
            "sketch3d.setProperty: {property} value {value:?} is not a bool"
        ))
    })
}

pub(super) fn solve<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = active_spatial_sketch(files, request.sketch_index)?;
    let dof = analyze_dof(sketch)?;
    encode(&SolveSketch3DResult {
        sketch_index: request.sketch_index,
        dof: dof.dof,
        status: dof.status.to_owned(),
        converged: true,
        healthy: true,
    })
}

pub(super) fn constraint_status<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = active_spatial_sketch(files, request.sketch_index)?;
    let dof = analyze_dof(sketch)?;
    encode(&ConstraintStatusResult {
        status: dof.status.to_owned(),
        dof: dof.dof,
        variables: dof.variables,
        equations: dof.equations,
        redundant: dof.redundant,
    })
}

pub(super) fn reference_key<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_spatial_sketch_with_doc(files, request.sketch_index)?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    encode(&SketchReferenceKeyResult {
        reference_key: format!("{guid}:sketch3d:{}", sketch.id().0),
    })
}
