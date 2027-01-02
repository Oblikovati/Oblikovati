// SPDX-License-Identifier: GPL-2.0-only
//! Detached Direct Edit B-rep transformations with exact topology history (#3918).
use super::delete_face::{DeleteFaceRequest, build_delete_face_candidate};
use super::*;
use crate::feature::direct_edit::{
    DirectEditOperationKind, DirectEditScaleMode, ResolvedDirectEdit,
};
use martensite_tkmath::gp::{Axis1, Direction3, GeneralTransform3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIGTransform, BRepBuilderAPITransform};

const SCALE_EPSILON: f64 = 1e-12;
const LINEAR_EPSILON: f64 = 1e-12;
const ANGLE_EPSILON: f64 = 1e-12;
const FACE_EDIT_EXPECTED: &str = "an edit of the whole body, a move of flat faces, a size offset of faces, or a delete of faces as the only step";

impl NamedSolid {
    /// Apply ordered Direct Edit operations to a detached current solid (#3918).
    /// Example: `body.direct_edit_candidate(&history, document, &resolved)?`.
    pub fn direct_edit_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedDirectEdit,
    ) -> Result<BlendCandidate, String> {
        let achieved = self.achieved_tolerance();
        match self {
            Self::Prism(prism) => build_direct_edit(
                prism.blend_input_topology(history, document)?,
                history,
                document,
                input,
                achieved,
            ),
            Self::Derived(body) => body.direct_edit_candidate(history, document, input, achieved),
        }
    }
}

pub(super) fn build_direct_edit(
    mut input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    resolved: &ResolvedDirectEdit,
    achieved: Option<PrismAchievedTolerance>,
) -> Result<BlendCandidate, String> {
    if resolved.operations.is_empty() {
        return Err("direct edit operations []: expected at least one sub-operation".into());
    }
    if let [DirectEditOperationKind::Delete { faces }] = resolved.operations.as_slice() {
        return delete_only_edit(input, history, document, faces);
    }
    let (shape, originals) = input.copy_body_and_sources("direct edit input")?;
    let (shape, tracked) = run_direct_edit_ops(shape, &originals, &resolved.operations)?;
    let records = direct_edit_records(originals, tracked);
    Ok(input.into_candidate(history, document, shape, records, achieved))
}

fn delete_only_edit(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    faces: &[Vec<u8>],
) -> Result<BlendCandidate, String> {
    let req = DeleteFaceRequest {
        faces,
        heal_remaining_faces: true,
        select_lump_or_void: false,
    };
    build_delete_face_candidate(input, history, document, &req)
}

fn run_direct_edit_ops(
    mut shape: Shape,
    originals: &[(Vec<u8>, Shape)],
    operations: &[DirectEditOperationKind],
) -> Result<(Shape, Vec<Shape>), String> {
    let mut tracked: Vec<Shape> = originals.iter().map(|(_, s)| s.clone()).collect();
    for op in operations {
        let faces = selected_shapes(op, originals, &tracked)?;
        (shape, tracked) = apply_operation(&shape, &tracked, (op, &faces))?;
    }
    crate::kernel::checked_shape::require_geometry(&shape, "direct edit result")
        .map_err(|cause| cause.to_string())?;
    crate::kernel::checked_shape::analytic_properties(&shape, "direct edit result")
        .map_err(|cause| cause.to_string())?;
    Ok((shape, tracked))
}

fn direct_edit_records(
    originals: Vec<(Vec<u8>, Shape)>,
    tracked: Vec<Shape>,
) -> Vec<BlendHistoryRecord> {
    originals
        .into_iter()
        .zip(tracked)
        .map(|((name, source), output)| BlendHistoryRecord {
            name,
            source,
            generated: Vec::new(),
            modified: vec![output],
            deleted: false,
            transient: false,
        })
        .collect()
}

/// The present shapes of the faces that a move selects. An empty list selects the whole body.
fn selected_shapes(
    op: &DirectEditOperationKind,
    originals: &[(Vec<u8>, Shape)],
    tracked: &[Shape],
) -> Result<Vec<Shape>, String> {
    let mode = op.mode().label();
    let faces = match op {
        DirectEditOperationKind::Move { faces, .. }
        | DirectEditOperationKind::Size { faces, .. } => faces,
        DirectEditOperationKind::Rotate { faces, .. } if !faces.is_empty() => {
            return Err(format!(
                "direct edit {mode} of {} faces: expected {FACE_EDIT_EXPECTED}",
                faces.len()
            ));
        }
        _ => return Ok(Vec::new()),
    };
    resolve_selected_faces(faces, originals, tracked, mode)
}

fn resolve_selected_faces(
    faces: &[Vec<u8>],
    originals: &[(Vec<u8>, Shape)],
    tracked: &[Shape],
    mode: &str,
) -> Result<Vec<Shape>, String> {
    faces
        .iter()
        .map(|key| {
            originals
                .iter()
                .position(|(name, _)| name == key)
                .map(|i| tracked[i].clone())
                .ok_or_else(|| format!("direct edit {mode}: expected faces that the body has now"))
        })
        .collect()
}

fn apply_operation(
    s: &Shape,
    t: &[Shape],
    (op, faces): (&DirectEditOperationKind, &[Shape]),
) -> Result<(Shape, Vec<Shape>), String> {
    if let Some(res) = try_apply_scale(s, t, op).or_else(|| try_apply_rotate(s, t, op)) {
        return res;
    }
    match *op {
        DirectEditOperationKind::Move { translation, .. } => {
            apply_move_op(s, t, faces, translation)
        }
        DirectEditOperationKind::Size { offset, .. } => apply_size_op(s, t, faces, offset),
        _ => Err(format!(
            "direct edit {}: expected {FACE_EDIT_EXPECTED}",
            op.mode().label()
        )),
    }
}

fn apply_size_op(
    shape: &Shape,
    tracked: &[Shape],
    faces: &[Shape],
    offset: f64,
) -> Result<(Shape, Vec<Shape>), String> {
    if !offset.is_finite() {
        return Err(format!(
            "direct edit size {offset:?}: expected a finite offset"
        ));
    }
    if faces.is_empty() {
        return Err("direct edit size: expected at least one face".into());
    }
    if offset.abs() <= LINEAR_EPSILON {
        return Ok((shape.clone(), tracked.to_vec()));
    }
    super::face_offset::size_faces(shape, tracked, faces, offset)
}

fn try_apply_scale(
    s: &Shape,
    t: &[Shape],
    op: &DirectEditOperationKind,
) -> Option<Result<(Shape, Vec<Shape>), String>> {
    let DirectEditOperationKind::Scale {
        mode,
        uniform,
        factors,
        base,
    } = *op
    else {
        return None;
    };
    Some(scale_op(s, t, mode, uniform, factors, base))
}

fn try_apply_rotate(
    s: &Shape,
    t: &[Shape],
    op: &DirectEditOperationKind,
) -> Option<Result<(Shape, Vec<Shape>), String>> {
    let DirectEditOperationKind::Rotate {
        origin,
        axis,
        angle_deg,
        ..
    } = *op
    else {
        return None;
    };
    Some(rotate_op(s, t, origin, axis, angle_deg))
}

fn scale_op(
    shape: &Shape,
    tracked: &[Shape],
    mode: DirectEditScaleMode,
    uniform: f64,
    factors: [f64; 3],
    base: Option<[f64; 3]>,
) -> Result<(Shape, Vec<Shape>), String> {
    let scale = match mode {
        DirectEditScaleMode::Uniform => [uniform, uniform, uniform],
        DirectEditScaleMode::NonUniform => factors,
    };
    let center = match base {
        Some(base) => base,
        None => super::bounds::shape_bounds_center(shape)?,
    };
    apply_scale(shape, tracked, scale, center)
}

fn apply_move_op(
    shape: &Shape,
    tracked: &[Shape],
    faces: &[Shape],
    translation: [f64; 3],
) -> Result<(Shape, Vec<Shape>), String> {
    if translation.iter().all(|c| c.abs() <= LINEAR_EPSILON) {
        return Ok((shape.clone(), tracked.to_vec()));
    }
    if !faces.is_empty() {
        return super::face_offset::move_flat_faces(shape, tracked, faces, translation);
    }
    let trsf = Transform3::translation(translation);
    apply_rigid_transform(shape, tracked, trsf, false)
}

fn rotate_op(
    shape: &Shape,
    tracked: &[Shape],
    origin: [f64; 3],
    axis: [f64; 3],
    angle_deg: f64,
) -> Result<(Shape, Vec<Shape>), String> {
    if angle_deg.abs() <= ANGLE_EPSILON {
        return Ok((shape.clone(), tracked.to_vec()));
    }
    let dir = unit_direction(axis)?;
    let trsf = Transform3::rotation(
        Axis1::new(Point3::new(origin[0], origin[1], origin[2]), dir),
        angle_deg.to_radians(),
    )
    .map_err(|cause| cause.to_string())?;
    apply_rigid_transform(shape, tracked, trsf, false)
}

fn apply_scale(
    shape: &Shape,
    tracked: &[Shape],
    [sx, sy, sz]: [f64; 3],
    center: [f64; 3],
) -> Result<(Shape, Vec<Shape>), String> {
    validate_scale_factors([sx, sy, sz])?;
    let uniform_like = (sx - sy).abs() <= SCALE_EPSILON && (sy - sz).abs() <= SCALE_EPSILON;
    if uniform_like && (sx - 1.0).abs() <= SCALE_EPSILON {
        return Ok((shape.clone(), tracked.to_vec()));
    }
    if uniform_like {
        let mut trsf = Transform3::default();
        trsf.set_scale(Point3::new(center[0], center[1], center[2]), sx)
            .map_err(|cause| cause.to_string())?;
        return apply_rigid_transform(shape, tracked, trsf, true);
    }
    apply_non_uniform_scale(shape, tracked, [sx, sy, sz], center)
}

fn validate_scale_factors([sx, sy, sz]: [f64; 3]) -> Result<(), String> {
    for (axis, value) in [("X", sx), ("Y", sy), ("Z", sz)] {
        if !value.is_finite() || value <= 0.0 {
            return Err(format!(
                "direct edit scale {axis} {value:?}: expected a finite positive factor"
            ));
        }
    }
    Ok(())
}

fn build_non_uniform_gtrsf(
    [sx, sy, sz]: [f64; 3],
    center: [f64; 3],
) -> Result<GeneralTransform3, String> {
    let mut gtrsf = GeneralTransform3::default();
    for (row, (s, c)) in [(sx, center[0]), (sy, center[1]), (sz, center[2])]
        .into_iter()
        .enumerate()
    {
        let r = (row + 1) as i32;
        gtrsf.set_value(r, r, s).map_err(|e| e.to_string())?;
        gtrsf
            .set_value(r, 4, (1.0 - s) * c)
            .map_err(|e| e.to_string())?;
    }
    Ok(gtrsf)
}

fn apply_non_uniform_scale(
    shape: &Shape,
    tracked: &[Shape],
    factors: [f64; 3],
    center: [f64; 3],
) -> Result<(Shape, Vec<Shape>), String> {
    let gtrsf = build_non_uniform_gtrsf(factors, center)?;
    let mut deformed =
        BRepBuilderAPIGTransform::with_shape(shape, gtrsf, false).map_err(|c| c.to_string())?;
    let next_shape = deformed.shape().map_err(|c| c.to_string())?.clone();
    let next_tracked = tracked
        .iter()
        .map(|item| {
            deformed
                .modified_shape(item)
                .map_err(|cause| format!("direct edit non-uniform scale history: {cause}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((next_shape, next_tracked))
}

fn apply_rigid_transform(
    shape: &Shape,
    tracked: &[Shape],
    trsf: Transform3,
    copy_geom: bool,
) -> Result<(Shape, Vec<Shape>), String> {
    let mut moved = BRepBuilderAPITransform::with_shape(shape, trsf, copy_geom, false)
        .map_err(|cause| cause.to_string())?;
    let next_shape = moved.shape().map_err(|cause| cause.to_string())?.clone();
    let next_tracked = tracked
        .iter()
        .map(|item| {
            moved
                .modified_shape(item)
                .map_err(|cause| format!("direct edit transform history: {cause}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((next_shape, next_tracked))
}

fn unit_direction(vector: [f64; 3]) -> Result<Direction3, String> {
    let scale = vector.into_iter().map(f64::abs).fold(0.0, f64::max);
    if scale == 0.0 || !scale.is_finite() {
        return Err(format!(
            "direct edit axis {vector:?}: expected a finite nonzero direction"
        ));
    }
    let [x, y, z] = vector.map(|v| v / scale);
    Direction3::new(x, y, z).map_err(|cause| cause.to_string())
}
