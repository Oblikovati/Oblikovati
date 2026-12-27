// SPDX-License-Identifier: GPL-2.0-only
//! Shared geometry trimming, slab inversion (flip-side-to-cut), and bound helpers (#4224, #4228).
use super::{
    extrude_surface_offset::{effective_offset_translation, extend_analytic_bound_face},
    hole_evaluation::analytic_bounds,
    *,
};
use crate::{
    feature::sketch_prism::{PrismBoolean, SurfaceExtrudeBound, SurfaceExtrudeBounds},
    identity::{DerivedReferenceName, SketchPrismReferenceRole, sketch_prism_reference_name},
    sketch::SketchPlane,
};
use martensite_tkbo::brep_algo_api::{
    BRepAlgoAPICommon, BRepAlgoAPICut, BRepAlgoAPIFuse, BRepAlgoAPISplitter,
};
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis3, Direction3, Plane3, Point3, Transform3};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
    brep_check::BRepCheckAnalyzer,
};

pub(super) fn build_flip_side_cut_shape(
    body_shape: &Shape,
    plane: SketchPlane,
    z_lo: f64,
    z_hi: f64,
    profile_shapes: &[Shape],
) -> Result<Shape, String> {
    if !z_lo.is_finite() || !z_hi.is_finite() || z_hi - z_lo <= crate::tolerances::DIRECTION_TOL {
        return Err(format!(
            "flip side to cut: expected finite nonzero span [{z_lo}, {z_hi}]"
        ));
    }
    let bounds = analytic_bounds(body_shape, "flip side to cut target")?;
    let recipe = plane.recipe();
    let origin = recipe.origin;
    let x_axis = recipe.x_axis;
    let y_axis = recipe.y_axis;
    let normal = plane.normal();
    let [x0, x1] = project_box_on_axis(bounds, origin, x_axis);
    let [y0, y1] = project_box_on_axis(bounds, origin, y_axis);
    let pad = ((x1 - x0).max(y1 - y0) * 0.5).max(10.0);
    let mut maker = BRepPrimAPIMakeBox::from_points(
        Point3::new(x0 - pad, y0 - pad, z_lo),
        Point3::new(x1 + pad, y1 + pad, z_hi),
    )
    .map_err(|cause| format!("flip side to cut slab: {cause}"))?;
    let local_slab = maker
        .shape()
        .cloned()
        .map_err(|cause| format!("flip side to cut slab shape: {cause}"))?;
    let frame_dir = Direction3::new(normal[0], normal[1], normal[2])
        .map_err(|cause| format!("flip side to cut normal: {cause}"))?;
    let frame_x = Direction3::new(x_axis[0], x_axis[1], x_axis[2])
        .map_err(|cause| format!("flip side to cut x-axis: {cause}"))?;
    let target_axis = Axis3::new(
        Point3::new(origin[0], origin[1], origin[2]),
        frame_dir,
        frame_x,
    )
    .map_err(|cause| format!("flip side to cut frame: {cause}"))?;
    let trsf = Transform3::displacement(Axis3::default(), target_axis);
    let mut moved = BRepBuilderAPITransform::with_shape(&local_slab, trsf, true, false)
        .map_err(|cause| format!("flip side to cut slab transform: {cause}"))?;
    let mut slab = moved
        .shape()
        .cloned()
        .map_err(|cause| format!("flip side to cut transformed slab: {cause}"))?;
    for profile in profile_shapes {
        let cut = BRepAlgoAPICut::from_shapes(&slab, profile)
            .map_err(|cause| format!("flip side to cut slab subtraction: {cause}"))?;
        slab = cut.shape().to_shape();
    }
    Ok(slab)
}

pub(super) fn translate_shape(shape: &Shape, delta: [f64; 3]) -> Result<Shape, String> {
    let trsf = Transform3::translation(delta);
    let mut moved = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| format!("offset surface translate: {cause}"))?;
    moved
        .shape()
        .cloned()
        .map_err(|cause| format!("offset surface translated shape: {cause}"))
}

pub(crate) fn fuse_shapes(a: &Shape, b: &Shape) -> Result<Shape, String> {
    let fuse = BRepAlgoAPIFuse::from_shapes(a, b).map_err(|cause| format!("fuse: {cause}"))?;
    Ok(fuse.shape().to_shape())
}

pub(super) fn collect_bound_z_range(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    origin: [f64; 3],
    normal: [f64; 3],
    bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
    target: Option<(&NamedSolid, PrismBoolean)>,
) -> Result<(f64, f64), String> {
    let mut z_min = f64::INFINITY;
    let mut z_max = f64::NEG_INFINITY;
    for bound in [&bounds.from, &bounds.to].into_iter().flatten() {
        let [lo, hi] = bound_z_interval(history, document, origin, normal, bound)?;
        z_min = z_min.min(lo);
        z_max = z_max.max(hi);
    }
    if let Some((body, _)) = target {
        let shape = body.native_shape(history, document)?;
        let [lo, hi] = project_box_on_axis(
            analytic_bounds(shape, "extrude target body")?,
            origin,
            normal,
        );
        z_min = z_min.min(lo);
        z_max = z_max.max(hi);
    }
    if !z_min.is_finite() || !z_max.is_finite() {
        return Err("extrude to surface: expected finite target surface bounds".into());
    }
    Ok((z_min, z_max))
}

pub(super) fn bound_z_interval(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    origin: [f64; 3],
    normal: [f64; 3],
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
) -> Result<[f64; 2], String> {
    match bound {
        SurfaceExtrudeBound::Face(body, key) => {
            let shape = body.named_face_shape(history, document, key)?;
            Ok(project_box_on_axis(
                analytic_bounds(&shape, "extrude target face")?,
                origin,
                normal,
            ))
        }
        SurfaceExtrudeBound::OffsetFace {
            body,
            key,
            translation,
            offset,
            reverse_offset,
        } => {
            let shape = body.named_face_shape(history, document, key)?;
            let delta =
                effective_offset_translation(&shape, *translation, *offset, *reverse_offset);
            let [lo, hi] = project_box_on_axis(
                analytic_bounds(&shape, "extrude offset target face")?,
                origin,
                normal,
            );
            let dz: f64 = (0..3).map(|i| delta[i] * normal[i]).sum();
            Ok([lo + dz, hi + dz])
        }
        SurfaceExtrudeBound::Plane(p_origin, _) => {
            let z: f64 = (0..3).map(|i| (p_origin[i] - origin[i]) * normal[i]).sum();
            Ok([z, z])
        }
        SurfaceExtrudeBound::UpToNext(body)
        | SurfaceExtrudeBound::UpToBody(body)
        | SurfaceExtrudeBound::ThroughAll(body) => {
            let shape = body.native_shape(history, document)?;
            Ok(project_box_on_axis(
                analytic_bounds(shape, "extrude bound body")?,
                origin,
                normal,
            ))
        }
    }
}

pub(super) fn build_bound_tool(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    half_size: f64,
) -> Result<Shape, String> {
    match bound {
        SurfaceExtrudeBound::Face(body, key) => {
            let face = body.named_face_shape(history, document, key)?;
            Ok(extend_analytic_bound_face(&face, half_size))
        }
        SurfaceExtrudeBound::OffsetFace {
            body,
            key,
            translation,
            offset,
            reverse_offset,
        } => {
            let face = body.named_face_shape(history, document, key)?;
            let delta = effective_offset_translation(&face, *translation, *offset, *reverse_offset);
            let extended = extend_analytic_bound_face(&face, half_size);
            translate_shape(&extended, delta)
        }
        SurfaceExtrudeBound::Plane(origin, normal) => {
            let dir = Direction3::new(normal[0], normal[1], normal[2])
                .map_err(|cause| format!("extrude bound plane normal: {cause}"))?;
            let plane = Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
                .map_err(|cause| format!("extrude bound plane: {cause}"))?;
            let mut maker = BRepBuilderAPIMakeFace::from_plane_bounds(
                plane,
                (-half_size, half_size, -half_size, half_size),
            )
            .map_err(|cause| format!("extrude bound plane face: {cause}"))?;
            maker
                .shape()
                .cloned()
                .map_err(|cause| format!("extrude bound plane face shape: {cause}"))
        }
        SurfaceExtrudeBound::UpToNext(body)
        | SurfaceExtrudeBound::UpToBody(body)
        | SurfaceExtrudeBound::ThroughAll(body) => body.native_shape(history, document).cloned(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn trim_directional_half(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    over_prism: &Shape,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    origin: [f64; 3],
    normal: [f64; 3],
    ext_lo: f64,
    ext_hi: f64,
    plane_half_size: f64,
    is_cut: bool,
) -> Result<Shape, String> {
    match bound {
        SurfaceExtrudeBound::ThroughAll(_) => Ok(over_prism.clone()),
        SurfaceExtrudeBound::UpToNext(body) => {
            let body_shape = body.native_shape(history, document)?;
            if is_cut {
                trim_up_to_next_cut(over_prism, body_shape, origin, normal, ext_lo)
            } else {
                let faces = collect_faces(body_shape)?;
                split_keep_near_sketch(over_prism, &faces, origin, normal, ext_lo, ext_hi)
            }
        }
        SurfaceExtrudeBound::UpToBody(body) => {
            let body_shape = body.native_shape(history, document)?;
            if is_cut {
                let common = BRepAlgoAPICommon::from_shapes(over_prism, body_shape)
                    .map_err(|cause| format!("extrude up-to-body cut intersection: {cause}"))?;
                let shape = common.shape().to_shape();
                let solids = collect_solids(&shape)?;
                if solids.is_empty() {
                    return Err("extrude up-to-body: profile does not intersect target body".into());
                }
                Ok(shape)
            } else {
                let faces = collect_faces(body_shape)?;
                split_keep_near_sketch(over_prism, &faces, origin, normal, ext_lo, ext_hi)
            }
        }
        SurfaceExtrudeBound::Face(..)
        | SurfaceExtrudeBound::OffsetFace { .. }
        | SurfaceExtrudeBound::Plane(..) => {
            let tool = build_bound_tool(history, document, bound, plane_half_size)?;
            split_keep_near_sketch(over_prism, &[tool], origin, normal, ext_lo, ext_hi)
        }
    }
}

fn trim_up_to_next_cut(
    over_prism: &Shape,
    body_shape: &Shape,
    origin: [f64; 3],
    normal: [f64; 3],
    ext_lo: f64,
) -> Result<Shape, String> {
    let common = BRepAlgoAPICommon::from_shapes(over_prism, body_shape)
        .map_err(|cause| format!("extrude up-to-next cut intersection: {cause}"))?;
    let intersected = common.shape().to_shape();
    let solids = collect_solids(&intersected)?;
    if solids.is_empty() {
        return Err("extrude up-to-next cut: profile does not intersect target body".into());
    }
    let positive_dir = ext_lo.abs() < 1e-2;
    let mut ranked: Vec<(f64, Shape)> = Vec::new();
    for solid in solids {
        let Ok(bounds) = analytic_bounds(&solid, "up-to-next cut piece") else {
            continue;
        };
        let [s_lo, s_hi] = project_box_on_axis(bounds, origin, normal);
        let dist = if positive_dir {
            s_lo.max(0.0)
        } else {
            (-s_hi).max(0.0)
        };
        ranked.push((dist, solid));
    }
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    ranked
        .into_iter()
        .next()
        .map(|(_, solid)| solid)
        .ok_or_else(|| "extrude up-to-next cut: no bounded wall intersection found".into())
}

pub(super) fn split_and_select_solid(
    over_prism: &Shape,
    tool_shapes: &[Shape],
    origin: [f64; 3],
    normal: [f64; 3],
    score: impl Fn(f64, f64) -> Option<(f64, f64)>,
) -> Result<Shape, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    let mut arguments = List::default();
    arguments.append(over_prism.clone());
    let mut tools = List::default();
    for tool in tool_shapes {
        tools.append(tool.clone());
    }
    splitter.set_arguments(&arguments);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|cause| format!("extrude to surface split: {cause}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("extrude to surface: BRepAlgoAPISplitter did not complete cleanly".into());
    }
    let solids = collect_solids(splitter.shape())?;
    if solids.len() < 2 {
        return Err(format!(
            "extrude to surface: target face(s) did not intersect and trim the extruded profile (produced {} solid(s))",
            solids.len()
        ));
    }
    let mut candidates: Vec<(f64, f64, Shape)> = Vec::new();
    for solid in solids {
        let Ok(bounds) = analytic_bounds(&solid, "extrude split piece") else {
            continue;
        };
        let [s_lo, s_hi] = project_box_on_axis(bounds, origin, normal);
        if let Some((primary, secondary)) = score(s_lo, s_hi) {
            candidates.push((primary, secondary, solid));
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    candidates
        .into_iter()
        .next()
        .map(|(_, _, solid)| solid)
        .ok_or_else(|| {
            "extrude to surface: no bounded solid piece remained between sketch and target face(s)"
                .into()
        })
}

pub(super) fn split_keep_near_sketch(
    over_prism: &Shape,
    tool_shapes: &[Shape],
    origin: [f64; 3],
    normal: [f64; 3],
    ext_lo: f64,
    ext_hi: f64,
) -> Result<Shape, String> {
    let cap_tol = 1e-2;
    let positive_dir = ext_lo.abs() < cap_tol;
    split_and_select_solid(over_prism, tool_shapes, origin, normal, |s_lo, s_hi| {
        if positive_dir {
            ((s_hi - ext_hi).abs() >= cap_tol).then_some((s_lo.abs(), s_hi))
        } else {
            ((s_lo - ext_lo).abs() >= cap_tol).then_some((s_hi.abs(), -s_lo))
        }
    })
}

pub(super) type NamedSolidFaces = (Vec<u8>, Vec<(Vec<u8>, Shape)>);

pub(super) fn name_solid_faces(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: crate::document_sketch::DocumentSketchId,
    role_prefix: &str,
    solid: &Shape,
) -> Result<NamedSolidFaces, String> {
    let body_key =
        sketch_prism_reference_name(document, feature, sketch_id, SketchPrismReferenceRole::Body)?;
    let faces = name_faces_of(document, feature, &body_key, role_prefix, solid)?;
    Ok((body_key, faces))
}

/// Name each face of `solid` from the name of its body and from its place in the solid.
pub(super) fn name_faces_of(
    document: DocumentGuid,
    feature: FeatureId,
    body: &Vec<u8>,
    role_prefix: &str,
    solid: &Shape,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let parents = std::slice::from_ref(body);
    let numbered = collect_faces(solid)?.into_iter().zip(1..);
    let names = numbered.map(|(face, number): (Shape, usize)| {
        let role = format!("{role_prefix}-{number}");
        let name = DerivedReferenceName::new(document, feature.0, 1, &role, parents)?;
        Ok((name.encode()?, face))
    });
    names.collect()
}

pub(super) fn validate_trimmed_solid(solid: &Shape) -> Result<(), String> {
    crate::kernel::checked_shape::require_geometry(solid, "extrude to surface")
        .map_err(|cause| cause.to_string())?;
    let valid = BRepCheckAnalyzer::new(solid, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| format!("extrude to surface BRepCheck failed: {cause}"))?;
    if !valid {
        return Err("extrude to surface: trimmed solid failed BRepCheck validation".into());
    }
    Ok(())
}

pub(super) fn shift_plane(plane: SketchPlane, offset: f64) -> Result<SketchPlane, String> {
    if offset == 0.0 {
        return Ok(plane);
    }
    let mut recipe = plane.recipe();
    let normal = plane.normal();
    recipe.origin = std::array::from_fn(|i| normal[i].mul_add(offset, recipe.origin[i]));
    SketchPlane::from_recipe(recipe, plane.options()).map_err(|cause| cause.to_string())
}

pub(super) fn project_box_on_axis(bounds: [f64; 6], origin: [f64; 3], axis: [f64; 3]) -> [f64; 2] {
    [false, true].map(|upper| {
        (0..3)
            .map(|i| {
                let extreme = if upper == (axis[i] >= 0.0) {
                    bounds[i + 3]
                } else {
                    bounds[i]
                };
                (extreme - origin[i]) * axis[i]
            })
            .sum::<f64>()
    })
}

pub(super) fn collect_solids(shape: &Shape) -> Result<Vec<Shape>, String> {
    collect_of_type(shape, ShapeEnum::Solid)
}

pub(super) fn collect_faces(shape: &Shape) -> Result<Vec<Shape>, String> {
    collect_of_type(shape, ShapeEnum::Face)
}

fn collect_of_type(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|cause| cause.to_string())?;
    (1..=map.extent())
        .map(|i| map.find_key(i).cloned().map_err(|cause| cause.to_string()))
        .collect()
}
