// SPDX-License-Identifier: GPL-2.0-only
//! Geometric constraint handlers (`sketch3d.constraints`, `sketch3d.addConstraint`, `sketch3d.deleteConstraint`).

use super::*;
use oblikovati_api::types::*;
use oblikovati_model::{
    history::RecipeReservations,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialAxis, SpatialSketch, SpatialSketchAxisConstraint, SpatialSketchCoincident,
        SpatialSketchColinearConstraint, SpatialSketchEqualConstraint, SpatialSketchFixConstraint,
        SpatialSketchParallelConstraint, SpatialSketchPerpendicularConstraint, SpatialSketchRecipe,
        SpatialSketchSmoothConstraint, SpatialSketchTangentConstraint,
    },
};

pub(super) fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let sketch = spatial_at(snapshot, request.sketch_index)?;
    let constraints = enumerate_constraints(sketch)?;
    encode(&ListConstraints3DResult {
        constraints: Some(constraints),
    })
}

fn enumerate_constraints(sketch: &SpatialSketch) -> Result<Vec<Constraint3DInfo>, Error> {
    let mut out = Vec::new();
    let mut push = |kind: Geometric3DConstraintKind, entities: Vec<u64>| -> Result<(), Error> {
        let index = wire_count(out.len())?;
        out.push(Constraint3DInfo {
            index,
            kind: kind.0.into_owned(),
            entities: Some(entities),
        });
        Ok(())
    };
    for c in sketch.constraints() {
        push(GEO3_D_COINCIDENT, vec![c.point.0, c.curve.0])?;
    }
    for c in sketch.axis_constraints() {
        push(axis_kind(c.axis), vec![c.line.0])?;
    }
    for c in sketch.fix_constraints() {
        push(GEO3_D_GROUND, vec![c.entity.0])?;
    }
    for c in sketch.colinear_constraints() {
        push(GEO3_D_COLLINEAR, vec![c.first_line.0, c.second_line.0])?;
    }
    for c in sketch.equal_constraints() {
        push(GEO3_D_EQUAL, vec![c.first_entity.0, c.second_entity.0])?;
    }
    for c in sketch.parallel_constraints() {
        push(GEO3_D_PARALLEL, vec![c.first_line.0, c.second_line.0])?;
    }
    for c in sketch.perpendicular_constraints() {
        push(GEO3_D_PERPENDICULAR, vec![c.first_line.0, c.second_line.0])?;
    }
    for c in sketch.tangent_constraints() {
        push(GEO3_D_TANGENT, vec![c.spline.0, c.connected_curve.0])?;
    }
    for c in sketch.on_face_constraints() {
        push(GEO3_D_ON_FACE, vec![c.point.0])?;
    }
    for c in sketch.smooth_constraints() {
        push(GEO3_D_SMOOTH, vec![c.spline.0, c.connected_curve.0])?;
    }
    Ok(out)
}

fn axis_kind(axis: SpatialAxis) -> Geometric3DConstraintKind {
    match axis {
        SpatialAxis::X => GEO3_D_PARALLEL_TO_X_AXIS,
        SpatialAxis::Y => GEO3_D_PARALLEL_TO_Y_AXIS,
        SpatialAxis::Z => GEO3_D_PARALLEL_TO_Z_AXIS,
        SpatialAxis::Xy => GEO3_D_PARALLEL_TO_XY_PLANE,
        SpatialAxis::Yz => GEO3_D_PARALLEL_TO_YZ_PLANE,
        SpatialAxis::Xz => GEO3_D_PARALLEL_TO_XZ_PLANE,
    }
}

pub(super) fn add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: AddSketch3DConstraintArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Add 3D Sketch Constraint",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                add_constraint_to_recipe(&mut recipe, ids, &request)?;
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                let index = wire_count(enumerate_constraints(&updated)?.len().saturating_sub(1))?;
                let dof = analyze_dof(&updated)?.dof;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(AddSketch3DConstraintResult {
                    index,
                    kind: request.kind.clone(),
                    dof,
                })
            },
            |_snapshot, result| encode(&result),
        )
        .map_err(api_error)
}

fn add_constraint_to_recipe(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DConstraintArgs,
) -> Result<(), Error> {
    let refs = request.entities.as_deref().unwrap_or(&[]);
    let cid = ids.allocate_sketch_entity().map_err(api_error)?;
    let kind = request.kind.as_str();
    if kind == GEO3_D_COINCIDENT.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        recipe.constraints.push(SpatialSketchCoincident {
            id: cid,
            point: SketchEntityId(a),
            curve: SketchEntityId(b),
            hidden: false,
            external_sketch: None,
        });
    } else if kind == GEO3_D_GROUND.0.as_ref() {
        let e = require_one(&request.kind, refs)?;
        recipe.fix_constraints.push(SpatialSketchFixConstraint {
            id: cid,
            entity: SketchEntityId(e),
            hidden: false,
        });
    } else if kind == GEO3_D_COLLINEAR.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        recipe
            .colinear_constraints
            .push(SpatialSketchColinearConstraint {
                id: cid,
                first_line: SketchEntityId(a),
                second_line: SketchEntityId(b),
                hidden: false,
            });
    } else if kind == GEO3_D_EQUAL.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        recipe.equal_constraints.push(SpatialSketchEqualConstraint {
            id: cid,
            first_entity: SketchEntityId(a),
            second_entity: SketchEntityId(b),
            hidden: false,
        });
    } else if kind == GEO3_D_PARALLEL.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        recipe
            .parallel_constraints
            .push(SpatialSketchParallelConstraint {
                id: cid,
                first_line: SketchEntityId(a),
                second_line: SketchEntityId(b),
                hidden: false,
            });
    } else if kind == GEO3_D_PERPENDICULAR.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        recipe
            .perpendicular_constraints
            .push(SpatialSketchPerpendicularConstraint {
                id: cid,
                first_line: SketchEntityId(a),
                second_line: SketchEntityId(b),
                hidden: false,
            });
    } else if kind == GEO3_D_TANGENT.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        let (spline, curve) = order_spline_pair(recipe, a, b)?;
        recipe
            .tangent_constraints
            .push(SpatialSketchTangentConstraint {
                id: cid,
                spline,
                connected_curve: curve,
                hidden: false,
            });
    } else if kind == GEO3_D_SMOOTH.0.as_ref() {
        let [a, b] = require_two(&request.kind, refs)?;
        let (spline, curve) = order_spline_pair(recipe, a, b)?;
        recipe
            .smooth_constraints
            .push(SpatialSketchSmoothConstraint {
                id: cid,
                spline,
                connected_curve: curve,
                hidden: false,
            });
    } else if kind == GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref() {
        push_axis(recipe, cid, refs, &request.kind, SpatialAxis::X)?;
    } else if kind == GEO3_D_PARALLEL_TO_Y_AXIS.0.as_ref() {
        push_axis(recipe, cid, refs, &request.kind, SpatialAxis::Y)?;
    } else if kind == GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref() {
        push_axis(recipe, cid, refs, &request.kind, SpatialAxis::Z)?;
    } else if kind == GEO3_D_PARALLEL_TO_XY_PLANE.0.as_ref() {
        push_axis(recipe, cid, refs, &request.kind, SpatialAxis::Xy)?;
    } else if kind == GEO3_D_PARALLEL_TO_YZ_PLANE.0.as_ref() {
        push_axis(recipe, cid, refs, &request.kind, SpatialAxis::Yz)?;
    } else if kind == GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref() {
        push_axis(recipe, cid, refs, &request.kind, SpatialAxis::Xz)?;
    } else {
        return Err(Error(format!(
            "sketch3d.addConstraint: unsupported kind {kind:?}"
        )));
    }
    Ok(())
}

fn push_axis(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    refs: &[u64],
    kind: &str,
    axis: SpatialAxis,
) -> Result<(), Error> {
    let line = require_one(kind, refs)?;
    recipe.axis_constraints.push(SpatialSketchAxisConstraint {
        id,
        line: SketchEntityId(line),
        axis,
        hidden: false,
    });
    Ok(())
}

fn order_spline_pair(
    recipe: &SpatialSketchRecipe,
    a: u64,
    b: u64,
) -> Result<(SketchEntityId, SketchEntityId), Error> {
    let is_spline = |id: u64| recipe.splines.iter().any(|s| s.id.0 == id);
    if is_spline(a) {
        Ok((SketchEntityId(a), SketchEntityId(b)))
    } else if is_spline(b) {
        Ok((SketchEntityId(b), SketchEntityId(a)))
    } else {
        Err(Error(
            "sketch3d.addConstraint: tangent/smooth requires at least one spline entity".into(),
        ))
    }
}

fn require_one(kind: &str, refs: &[u64]) -> Result<u64, Error> {
    if refs.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addConstraint: {kind} needs 1 entity, got {}",
            refs.len()
        )));
    }
    Ok(refs[0])
}

fn require_two(kind: &str, refs: &[u64]) -> Result<[u64; 2], Error> {
    if refs.len() != 2 {
        return Err(Error(format!(
            "sketch3d.addConstraint: {kind} needs 2 entities, got {}",
            refs.len()
        )));
    }
    Ok([refs[0], refs[1]])
}

pub(super) fn delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: DeleteSketch3DConstraintArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Delete 3D Sketch Constraint",
            |snapshot, _ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let target = usize::try_from(request.constraint_index).map_err(|_| {
                    Error(format!(
                        "sketch3d.deleteConstraint: index {} out of range",
                        request.constraint_index
                    ))
                })?;
                remove_constraint_at(&mut recipe, target)?;
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(())
            },
            |_snapshot, ()| encode(&OKResult { ok: true }),
        )
        .map_err(api_error)
}

fn remove_constraint_at(recipe: &mut SpatialSketchRecipe, mut idx: usize) -> Result<(), Error> {
    macro_rules! try_remove {
        ($vec:expr) => {
            if idx < $vec.len() {
                $vec.remove(idx);
                return Ok(());
            }
            idx -= $vec.len();
        };
    }
    try_remove!(recipe.constraints);
    try_remove!(recipe.axis_constraints);
    try_remove!(recipe.fix_constraints);
    try_remove!(recipe.colinear_constraints);
    try_remove!(recipe.equal_constraints);
    try_remove!(recipe.parallel_constraints);
    try_remove!(recipe.perpendicular_constraints);
    try_remove!(recipe.tangent_constraints);
    try_remove!(recipe.on_face_constraints);
    if idx < recipe.smooth_constraints.len() {
        recipe.smooth_constraints.remove(idx);
        return Ok(());
    }
    Err(Error(
        "sketch3d.deleteConstraint: constraint index out of range".into(),
    ))
}
