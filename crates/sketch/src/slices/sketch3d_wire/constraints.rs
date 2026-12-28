// SPDX-License-Identifier: GPL-2.0-only
//! Geometric constraint handlers (`sketch3d.constraints`, `sketch3d.addConstraint`, `sketch3d.deleteConstraint`).

use super::*;
use crate::spatial_sketch::{
    SpatialAxis, SpatialSketchAxisConstraint, SpatialSketchCoincident,
    SpatialSketchColinearConstraint, SpatialSketchEqualConstraint, SpatialSketchFixConstraint,
    SpatialSketchOnFaceConstraint, SpatialSketchParallelConstraint,
    SpatialSketchPerpendicularConstraint, SpatialSketchRecipe, SpatialSketchSmoothConstraint,
    SpatialSketchTangentConstraint, project_point_onto_plane,
};
use oblikovati_api::types::*;

pub(super) fn list(sketches: &DocumentSketches, request: Sketch3DArgs) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let constraints = enumerate_constraints(sketch)?;
    encode_reply(&ListConstraints3DResult {
        constraints: Some(constraints),
    })
}

fn enumerate_constraints(sketch: &SpatialSketch) -> Result<Vec<Constraint3DInfo>, Error> {
    let mut out = Vec::new();
    append_basic_constraints(sketch, &mut out)?;
    append_pair_constraints(sketch, &mut out)?;
    Ok(out)
}

fn push_c(
    out: &mut Vec<Constraint3DInfo>,
    kind: Geometric3DConstraintKind,
    entities: Vec<u64>,
) -> Result<(), Error> {
    out.push(Constraint3DInfo {
        index: wire_count(out.len())?,
        kind: kind.0.into_owned(),
        entities: Some(entities),
    });
    Ok(())
}

fn append_basic_constraints(
    sketch: &SpatialSketch,
    out: &mut Vec<Constraint3DInfo>,
) -> Result<(), Error> {
    for c in sketch.constraints() {
        push_c(out, GEO3_D_COINCIDENT, vec![c.point.0, c.curve.0])?;
    }
    for c in sketch.axis_constraints() {
        push_c(out, axis_kind(c.axis), vec![c.line.0])?;
    }
    for c in sketch.fix_constraints() {
        push_c(out, GEO3_D_GROUND, vec![c.entity.0])?;
    }
    append_colinear_and_equal(sketch, out)
}

fn append_colinear_and_equal(
    sketch: &SpatialSketch,
    out: &mut Vec<Constraint3DInfo>,
) -> Result<(), Error> {
    for c in sketch.colinear_constraints() {
        push_c(out, GEO3_D_COLLINEAR, vec![c.first_line.0, c.second_line.0])?;
    }
    for c in sketch.equal_constraints() {
        push_c(out, GEO3_D_EQUAL, vec![c.first_entity.0, c.second_entity.0])?;
    }
    Ok(())
}

fn append_pair_constraints(
    sketch: &SpatialSketch,
    out: &mut Vec<Constraint3DInfo>,
) -> Result<(), Error> {
    for c in sketch.parallel_constraints() {
        push_c(out, GEO3_D_PARALLEL, vec![c.first_line.0, c.second_line.0])?;
    }
    for c in sketch.perpendicular_constraints() {
        push_c(
            out,
            GEO3_D_PERPENDICULAR,
            vec![c.first_line.0, c.second_line.0],
        )?;
    }
    append_surface_and_spline_constraints(sketch, out)
}

fn append_surface_and_spline_constraints(
    sketch: &SpatialSketch,
    out: &mut Vec<Constraint3DInfo>,
) -> Result<(), Error> {
    for c in sketch.tangent_constraints() {
        push_c(out, GEO3_D_TANGENT, vec![c.spline.0, c.connected_curve.0])?;
    }
    for c in sketch.on_face_constraints() {
        push_c(out, GEO3_D_ON_FACE, vec![c.point.0])?;
    }
    for c in sketch.smooth_constraints() {
        push_c(out, GEO3_D_SMOOTH, vec![c.spline.0, c.connected_curve.0])?;
    }
    Ok(())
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

pub(super) fn add(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: AddSketch3DConstraintArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    add_constraint_to_recipe(&mut recipe, ids, host, &request)?;
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    let index = wire_count(enumerate_constraints(&updated)?.len().saturating_sub(1))?;
    let dof = analyze_dof(&updated)?.dof;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&AddSketch3DConstraintResult {
        index,
        kind: request.kind,
        dof,
    })
}

fn add_constraint_to_recipe(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    request: &AddSketch3DConstraintArgs,
) -> Result<(), Error> {
    let refs = request.entities.as_deref().unwrap_or(&[]);
    let cid = alloc_entity_id(ids)?;
    if let Some(axis) = parse_axis_kind(&request.kind) {
        return push_axis(recipe, cid, refs, &request.kind, axis);
    }
    if request.kind == GEO3_D_ON_FACE.0.as_ref() {
        return push_on_face(recipe, cid, refs, &request.face_ref, host);
    }
    if add_basic_constraint(recipe, cid, &request.kind, refs, &request.face_ref)? {
        return Ok(());
    }
    add_pair_constraint(recipe, cid, &request.kind, refs)
}

fn parse_axis_kind(kind: &str) -> Option<SpatialAxis> {
    if kind == GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref() {
        Some(SpatialAxis::X)
    } else if kind == GEO3_D_PARALLEL_TO_Y_AXIS.0.as_ref() {
        Some(SpatialAxis::Y)
    } else if kind == GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref() {
        Some(SpatialAxis::Z)
    } else if kind == GEO3_D_PARALLEL_TO_XY_PLANE.0.as_ref() {
        Some(SpatialAxis::Xy)
    } else if kind == GEO3_D_PARALLEL_TO_YZ_PLANE.0.as_ref() {
        Some(SpatialAxis::Yz)
    } else if kind == GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref() {
        Some(SpatialAxis::Xz)
    } else {
        None
    }
}

fn push_on_face(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    refs: &[u64],
    face_ref: &str,
    host: &SpatialHostGeometry,
) -> Result<(), Error> {
    let point = SketchEntityId(require_one(GEO3_D_ON_FACE.0.as_ref(), refs)?);
    let plane = host_context::resolve_plane_frame(face_ref, host)?;
    project_point_to_plane(&mut recipe.points, point, &plane)?;
    let c = SpatialSketchOnFaceConstraint {
        id,
        point,
        face_index: plane.face_index,
        hidden: false,
    };
    recipe.on_face_constraints.push(c);
    Ok(())
}

fn project_point_to_plane(
    points: &mut [crate::spatial_sketch::SpatialSketchPoint],
    point: SketchEntityId,
    plane: &host_context::ResolvedPlane,
) -> Result<(), Error> {
    if let Some(pt) = points.iter_mut().find(|p| p.id == point) {
        pt.position =
            project_point_onto_plane(pt.position, plane.origin, plane.normal).map_err(Error)?;
    }
    Ok(())
}

fn add_basic_constraint(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    kind: &str,
    refs: &[u64],
    face_ref: &str,
) -> Result<bool, Error> {
    match kind {
        k if k == GEO3_D_COINCIDENT.0.as_ref() => {
            push_coincident(recipe, id, require_two(kind, refs)?, face_ref)?
        }
        k if k == GEO3_D_GROUND.0.as_ref() => push_fix(recipe, id, require_one(kind, refs)?),
        k if k == GEO3_D_COLLINEAR.0.as_ref() => {
            push_colinear(recipe, id, require_two(kind, refs)?)
        }
        k if k == GEO3_D_EQUAL.0.as_ref() => push_equal(recipe, id, require_two(kind, refs)?),
        _ => return Ok(false),
    }
    Ok(true)
}

fn push_coincident(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    [a, b]: [u64; 2],
    face_ref: &str,
) -> Result<(), Error> {
    let external_sketch = parse_external_sketch_ref(face_ref)?;
    recipe.constraints.push(SpatialSketchCoincident {
        id,
        point: SketchEntityId(a),
        curve: SketchEntityId(b),
        hidden: false,
        external_sketch,
    });
    Ok(())
}

fn parse_external_sketch_ref(face_ref: &str) -> Result<Option<DocumentSketchId>, Error> {
    let Some(raw) = face_ref.strip_prefix("planar_sketch:") else {
        return Ok(None);
    };
    let id = raw.parse::<u64>().map_err(|_| {
        Error(format!(
            "sketch3d.addConstraint: invalid planar sketch reference {face_ref:?}"
        ))
    })?;
    Ok(Some(DocumentSketchId(id)))
}

fn push_fix(recipe: &mut SpatialSketchRecipe, id: SketchEntityId, entity: u64) {
    recipe.fix_constraints.push(SpatialSketchFixConstraint {
        id,
        entity: SketchEntityId(entity),
        hidden: false,
    });
}

fn push_colinear(recipe: &mut SpatialSketchRecipe, id: SketchEntityId, [a, b]: [u64; 2]) {
    recipe
        .colinear_constraints
        .push(SpatialSketchColinearConstraint {
            id,
            first_line: SketchEntityId(a),
            second_line: SketchEntityId(b),
            hidden: false,
        });
}

fn push_equal(recipe: &mut SpatialSketchRecipe, id: SketchEntityId, [a, b]: [u64; 2]) {
    recipe.equal_constraints.push(SpatialSketchEqualConstraint {
        id,
        first_entity: SketchEntityId(a),
        second_entity: SketchEntityId(b),
        hidden: false,
    });
}

fn add_pair_constraint(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    kind: &str,
    refs: &[u64],
) -> Result<(), Error> {
    if kind == GEO3_D_PARALLEL.0.as_ref() {
        push_parallel(recipe, id, require_two(kind, refs)?);
        return Ok(());
    }
    if kind == GEO3_D_PERPENDICULAR.0.as_ref() {
        push_perpendicular(recipe, id, require_two(kind, refs)?);
        return Ok(());
    }
    if kind == GEO3_D_TANGENT.0.as_ref() || kind == GEO3_D_SMOOTH.0.as_ref() {
        let smooth = kind == GEO3_D_SMOOTH.0.as_ref();
        return push_spline_relation(recipe, id, require_two(kind, refs)?, smooth);
    }
    Err(unsupported_constraint_kind(kind))
}

fn unsupported_constraint_kind(kind: &str) -> Error {
    Error(format!(
        "sketch3d.addConstraint: unsupported kind {kind:?} (expected coincident|ground|collinear|equal|parallel|perpendicular|tangent|smooth|onFace|parallelTo*)"
    ))
}

fn push_parallel(recipe: &mut SpatialSketchRecipe, id: SketchEntityId, [a, b]: [u64; 2]) {
    recipe
        .parallel_constraints
        .push(SpatialSketchParallelConstraint {
            id,
            first_line: SketchEntityId(a),
            second_line: SketchEntityId(b),
            hidden: false,
        });
}

fn push_perpendicular(recipe: &mut SpatialSketchRecipe, id: SketchEntityId, [a, b]: [u64; 2]) {
    recipe
        .perpendicular_constraints
        .push(SpatialSketchPerpendicularConstraint {
            id,
            first_line: SketchEntityId(a),
            second_line: SketchEntityId(b),
            hidden: false,
        });
}

fn push_spline_relation(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    [a, b]: [u64; 2],
    smooth: bool,
) -> Result<(), Error> {
    let (spline, connected_curve) = order_spline_pair(recipe, a, b)?;
    let relation = (id, spline, connected_curve);
    if smooth {
        push_smooth_relation(recipe, relation);
    } else {
        push_tangent_relation(recipe, relation);
    }
    Ok(())
}

fn push_smooth_relation(
    recipe: &mut SpatialSketchRecipe,
    (id, spline, connected_curve): (SketchEntityId, SketchEntityId, SketchEntityId),
) {
    recipe
        .smooth_constraints
        .push(SpatialSketchSmoothConstraint {
            id,
            spline,
            connected_curve,
            hidden: false,
        });
}

fn push_tangent_relation(
    recipe: &mut SpatialSketchRecipe,
    (id, spline, connected_curve): (SketchEntityId, SketchEntityId, SketchEntityId),
) {
    recipe
        .tangent_constraints
        .push(SpatialSketchTangentConstraint {
            id,
            spline,
            connected_curve,
            hidden: false,
        });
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
        Err(Error(format!(
            "sketch3d.addConstraint: tangent/smooth entities [{a}, {b}] contain no spline (expected at least one spline id)"
        )))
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

pub(super) fn delete(
    sketches: &mut DocumentSketches,
    request: DeleteSketch3DConstraintArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let target = usize::try_from(request.constraint_index).map_err(|_| {
        Error(format!(
            "sketch3d.deleteConstraint: index {} out of range (expected >= 0)",
            request.constraint_index
        ))
    })?;
    remove_constraint_at(&mut recipe, target)?;
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&OKResult { ok: true })
}

fn remove_constraint_at(recipe: &mut SpatialSketchRecipe, idx: usize) -> Result<(), Error> {
    let rem = match remove_from_basic(recipe, idx) {
        Ok(()) => return Ok(()),
        Err(rem) => rem,
    };
    if remove_from_pair(recipe, rem) {
        return Ok(());
    }
    Err(Error(format!(
        "sketch3d.deleteConstraint: constraint index {idx} out of range (expected < total constraints)"
    )))
}

fn remove_from_basic(recipe: &mut SpatialSketchRecipe, mut idx: usize) -> Result<(), usize> {
    let removed = remove_vec(&mut recipe.constraints, &mut idx)
        || remove_vec(&mut recipe.axis_constraints, &mut idx)
        || remove_vec(&mut recipe.fix_constraints, &mut idx)
        || remove_vec(&mut recipe.colinear_constraints, &mut idx)
        || remove_vec(&mut recipe.equal_constraints, &mut idx);
    if removed { Ok(()) } else { Err(idx) }
}

fn remove_from_pair(recipe: &mut SpatialSketchRecipe, mut idx: usize) -> bool {
    remove_vec(&mut recipe.parallel_constraints, &mut idx)
        || remove_vec(&mut recipe.perpendicular_constraints, &mut idx)
        || remove_vec(&mut recipe.tangent_constraints, &mut idx)
        || remove_vec(&mut recipe.on_face_constraints, &mut idx)
        || remove_vec(&mut recipe.smooth_constraints, &mut idx)
}

fn remove_vec<T>(vec: &mut Vec<T>, idx: &mut usize) -> bool {
    if *idx < vec.len() {
        vec.remove(*idx);
        return true;
    }
    *idx -= vec.len();
    false
}
