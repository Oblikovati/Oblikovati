// SPDX-License-Identifier: GPL-2.0-only
//! Geometry and lineage helpers for Part Pattern Mirror B-rep evaluation (#3918).
use super::super::*;
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::{
    topexp,
    topods::{Builder, Shape, Shell},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use oblikovati_model::{
    feature::{
        FeatureId,
        draft::{DraftMode, DraftPartingTool, ResolvedDraft},
        mirror::ResolvedMirrorPlane,
    },
    identity::ReferenceEnvelope,
};

pub(super) fn mirror_failure(
    feature: FeatureId,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, cause)
            .for_feature(feature),
    )
}

pub(super) fn body_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(prism) => prism.certification().map(|item| item.resolution),
        NamedSolid::Derived(derived) => derived.resolution(),
    }
}

pub(super) fn mirror_transform(plane: ResolvedMirrorPlane) -> Result<Transform3, String> {
    let [nx, ny, nz] = plane.normal;
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return Err(format!(
            "mirror plane normal {:?}: expected nonzero normal",
            plane.normal
        ));
    }
    let dir = Direction3::new(nx / len, ny / len, nz / len).map_err(|e| e.to_string())?;
    let axis = Axis2::new(
        Point3::new(plane.origin[0], plane.origin[1], plane.origin[2]),
        dir,
    )
    .map_err(|e| e.to_string())?;
    Ok(Transform3::mirror_plane(axis))
}

pub(super) fn reflect_solid_shape(source: &Shape, transform: Transform3) -> Result<Shape, String> {
    let mut copier = crate::checked_shape::copy_shape(source, "mirror solid input")
        .map_err(|e| e.to_string())?;
    let copied = copier.shape().map_err(|e| e.to_string())?.clone();
    let mut moved = BRepBuilderAPITransform::with_shape(&copied, transform, true, false)
        .map_err(|e| e.to_string())?;
    let reflected = moved.shape().map_err(|e| e.to_string())?.clone();
    crate::checked_shape::require_geometry(&reflected, "mirror solid result")
        .map_err(|e| e.to_string())?;
    crate::checked_shape::analytic_properties(&reflected, "mirror solid result")
        .map_err(|e| e.to_string())?;
    Ok(reflected)
}

pub(super) fn reflect_surface_shell(
    source: &Shape,
    transform: Transform3,
) -> Result<Shape, String> {
    let mut copier = crate::checked_shape::copy_shape(source, "mirror surface input")
        .map_err(|e| e.to_string())?;
    let copied = copier.shape().map_err(|e| e.to_string())?.clone();
    let mut moved = BRepBuilderAPITransform::with_shape(&copied, transform, true, false)
        .map_err(|e| e.to_string())?;
    let reflected = moved.shape().map_err(|e| e.to_string())?.clone();
    if matches!(reflected.shape_type(), Ok(ShapeEnum::Shell)) {
        return Ok(reflected);
    }
    let mut face_map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(&reflected, ShapeEnum::Face, &mut face_map)
        .map_err(|e| e.to_string())?;
    let faces = (1..=face_map.extent())
        .map(|index| face_map.find_key(index).cloned().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    if faces.is_empty() {
        return Err("mirror surface: reflected shell has no faces".into());
    }
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    for face in &faces {
        builder
            .add(&mut shell_shape, face)
            .map_err(|e| e.to_string())?;
    }
    Ok(shell_shape)
}

pub(super) fn fuse_shapes(a: &Shape, b: &Shape) -> Result<Shape, String> {
    let mut copy_a =
        crate::checked_shape::copy_shape(a, "mirror fuse a").map_err(|e| e.to_string())?;
    let shape_a = copy_a.shape().map_err(|e| e.to_string())?.clone();
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let mut args = List::default();
    args.append(shape_a);
    let mut tools = List::default();
    tools.append(b.clone());
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_operation(Operation::Fuse);
    boolean.build().map_err(|e| e.to_string())?;
    if !boolean.is_done() || boolean.has_errors() {
        return Err("mirror solid join: Fuse operation failed".into());
    }
    let result = boolean.shape().clone();
    crate::checked_shape::require_geometry(&result, "mirror join result")
        .map_err(|e| e.to_string())?;
    crate::checked_shape::analytic_properties(&result, "mirror join result")
        .map_err(|e| e.to_string())?;
    Ok(result)
}

pub(super) fn prior_non_body_keys(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    primary_body: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    let mut keys = body.reference_keys(history, document)?;
    keys.extend(body.subentity_reference_keys(history, document)?);
    if let NamedSolid::Derived(derived) = body {
        keys.extend(derived.live_keys().iter().cloned());
        keys.extend(derived.deleted_keys().iter().cloned());
    }
    keys.retain(|k| k.as_slice() != primary_body);
    keys.sort();
    keys.dedup();
    Ok(keys)
}

/// Locate live unblended edges opposite a source Chamfer/Fillet feature's generated faces.
pub(super) fn find_reflected_blend_edges(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    source: FeatureId,
    plane: ResolvedMirrorPlane,
    blend_size: f64,
) -> Result<Vec<Vec<u8>>, String> {
    let nlen = (plane.normal[0].powi(2) + plane.normal[1].powi(2) + plane.normal[2].powi(2)).sqrt();
    if nlen <= 1e-12 {
        return Ok(Vec::new());
    }
    let normal = plane.normal.map(|c| c / nlen);
    let reflect_pt = |p: [f64; 3]| -> [f64; 3] {
        let d = (p[0] - plane.origin[0]) * normal[0]
            + (p[1] - plane.origin[1]) * normal[1]
            + (p[2] - plane.origin[2]) * normal[2];
        [
            p[0] - 2.0 * d * normal[0],
            p[1] - 2.0 * d * normal[1],
            p[2] - 2.0 * d * normal[2],
        ]
    };

    let face_keys = body.face_reference_keys(history, document)?;
    let mut blend_centers = Vec::new();
    for key in &face_keys {
        if let Ok(env) = ReferenceEnvelope::decode(key)
            && env.context == source.0
            && let Ok(center) = body.face_bounds_center(history, document, key)
        {
            blend_centers.push(center);
        }
    }
    if blend_centers.is_empty() {
        return Ok(Vec::new());
    }

    let edge_keys = body.edge_reference_keys(history, document)?;
    let search_tol = (blend_size * 1.4).max(0.05);
    let mut matched = Vec::new();
    for orig_center in &blend_centers {
        let target = reflect_pt(*orig_center);
        let orig_dist = dist3(*orig_center, target);
        if orig_dist <= blend_size * 1.5 {
            continue;
        }
        let mut best: Option<(f64, Vec<u8>)> = None;
        for ekey in &edge_keys {
            if let Ok(env) = ReferenceEnvelope::decode(ekey)
                && env.context == source.0
            {
                continue;
            }
            let Ok((a, b, _)) = body.edge_span(history, document, ekey) else {
                continue;
            };
            let mid = [
                (a[0] + b[0]) * 0.5,
                (a[1] + b[1]) * 0.5,
                (a[2] + b[2]) * 0.5,
            ];
            let d = dist3(mid, target);
            if d <= search_tol && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, ekey.clone()));
            }
        }
        if let Some((_, key)) = best
            && !matched.contains(&key)
        {
            matched.push(key);
        }
    }
    Ok(matched)
}

/// Build a reflected `ResolvedDraft` targeting the mirrored faces of a source Draft feature.
pub(super) fn build_reflected_draft(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    source: FeatureId,
    draft: &ResolvedDraft,
    plane: ResolvedMirrorPlane,
) -> Result<Option<ResolvedDraft>, String> {
    let nlen = (plane.normal[0].powi(2) + plane.normal[1].powi(2) + plane.normal[2].powi(2)).sqrt();
    if nlen <= 1e-12 {
        return Ok(None);
    }
    let pn = plane.normal.map(|c| c / nlen);
    let reflect_pt = |p: [f64; 3]| -> [f64; 3] {
        let d = (p[0] - plane.origin[0]) * pn[0]
            + (p[1] - plane.origin[1]) * pn[1]
            + (p[2] - plane.origin[2]) * pn[2];
        [
            p[0] - 2.0 * d * pn[0],
            p[1] - 2.0 * d * pn[1],
            p[2] - 2.0 * d * pn[2],
        ]
    };
    let reflect_vec = |v: [f64; 3]| -> [f64; 3] {
        let d = v[0] * pn[0] + v[1] * pn[1] + v[2] * pn[2];
        [
            v[0] - 2.0 * d * pn[0],
            v[1] - 2.0 * d * pn[1],
            v[2] - 2.0 * d * pn[2],
        ]
    };

    let parting_plane = match &draft.parting_tool {
        None => None,
        Some(DraftPartingTool::OriginPlane(op)) => Some(op.frame()),
        Some(DraftPartingTool::Face(face_key)) => {
            let frame = body.face_plane(history, document, face_key)?;
            Some((frame.recipe().origin, frame.normal()))
        }
        Some(DraftPartingTool::WorkPlane(_)) => draft.parting_work_plane,
    };
    let (neutral_origin, mut pull_vec) = if !draft.pull_direction.is_empty() {
        let frame = body.face_plane(history, document, &draft.pull_direction)?;
        let origin = parting_plane
            .map(|(o, _)| o)
            .unwrap_or(frame.recipe().origin);
        (origin, frame.normal())
    } else if let Some((origin, normal)) = parting_plane {
        (origin, normal)
    } else {
        return Err("mirror draft: missing pull direction or neutral plane".into());
    };
    if draft.direction_flipped {
        pull_vec = pull_vec.map(|c| -c);
    }
    let reflected_origin = reflect_pt(neutral_origin);
    let reflected_pull = reflect_vec(pull_vec);
    let all_faces = body.face_reference_keys(history, document)?;

    let mut mirrored_faces = Vec::new();
    for orig_key in &draft.faces {
        let Ok(orig_center) = body.face_bounds_center(history, document, orig_key) else {
            continue;
        };
        let target = reflect_pt(orig_center);
        if dist3(orig_center, target) <= 1e-4 {
            continue;
        }
        let mut best: Option<(f64, Vec<u8>)> = None;
        for fkey in &all_faces {
            if draft.faces.contains(fkey)
                || (!draft.pull_direction.is_empty() && fkey == &draft.pull_direction)
            {
                continue;
            }
            if let Ok(fp) = body.face_plane(history, document, fkey) {
                let fn_ = fp.normal();
                let align = (fn_[0] * reflected_pull[0]
                    + fn_[1] * reflected_pull[1]
                    + fn_[2] * reflected_pull[2])
                    .abs();
                if align > 0.99 {
                    continue;
                }
            }
            let Ok(center) = body.face_bounds_center(history, document, fkey) else {
                continue;
            };
            let d = dist3(center, target);
            if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, fkey.clone()));
            }
        }
        if let Some((_, key)) = best
            && !mirrored_faces.contains(&key)
        {
            mirrored_faces.push(key);
        }
    }
    if mirrored_faces.is_empty() {
        return Ok(None);
    }
    Ok(Some(ResolvedDraft {
        mode: DraftMode::FixedPlane,
        pull_direction: Vec::new(),
        parting_tool: Some(DraftPartingTool::WorkPlane(source)),
        parting_work_plane: Some((reflected_origin, reflected_pull)),
        faces: mirrored_faces,
        angle_deg: draft.angle_deg,
        angle_mode: draft.angle_mode,
        direction_flipped: false,
        tangent_propagation: draft.tangent_propagation,
        has_shell_feature: false,
    }))
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
