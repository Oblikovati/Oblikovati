// SPDX-License-Identifier: GPL-2.0-only
//! Shared geometry trimming, slab inversion (flip-side-to-cut), and bound helpers (#4224, #4228).
mod face_trim;
mod trim;

pub(super) use face_trim::FaceTrim;
pub(super) use trim::{
    bound_z_interval, build_bound_tool, collect_bound_z_range, split_and_select_solid,
    trim_directional_half,
};

use super::{
    extrude_surface_offset::{effective_offset_translation, extend_analytic_bound_face},
    hole_evaluation::analytic_bounds,
    *,
};
use crate::{
    identity::{DerivedReferenceName, SketchPrismReferenceRole, sketch_prism_reference_name},
    sketch::SketchPlane,
};
use martensite_tkbo::brep_algo_api::{BRepAlgoAPICut, BRepAlgoAPIFuse};
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis3, Direction3, Point3, Transform3};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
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
    let slab = place_slab_on_plane(&build_local_cut_slab(bounds, plane, z_lo, z_hi)?, plane)?;
    subtract_profiles(slab, profile_shapes)
}

fn subtract_profiles(mut slab: Shape, profile_shapes: &[Shape]) -> Result<Shape, String> {
    for profile in profile_shapes {
        let cut = BRepAlgoAPICut::from_shapes(&slab, profile)
            .map_err(|cause| format!("flip side to cut slab subtraction: {cause}"))?;
        slab = cut.shape().to_shape();
    }
    Ok(slab)
}

fn build_local_cut_slab(
    bounds: [f64; 6],
    plane: SketchPlane,
    z_lo: f64,
    z_hi: f64,
) -> Result<Shape, String> {
    let recipe = plane.recipe();
    let [x0, x1] = project_box_on_axis(bounds, recipe.origin, recipe.x_axis);
    let [y0, y1] = project_box_on_axis(bounds, recipe.origin, recipe.y_axis);
    let pad = ((x1 - x0).max(y1 - y0) * 0.5).max(10.0);
    let mut maker = BRepPrimAPIMakeBox::from_points(
        Point3::new(x0 - pad, y0 - pad, z_lo),
        Point3::new(x1 + pad, y1 + pad, z_hi),
    )
    .map_err(|cause| format!("flip side to cut slab: {cause}"))?;
    maker
        .shape()
        .cloned()
        .map_err(|cause| format!("flip side to cut slab shape: {cause}"))
}

fn place_slab_on_plane(local_slab: &Shape, plane: SketchPlane) -> Result<Shape, String> {
    let (origin, x_axis, normal) = (plane.recipe().origin, plane.recipe().x_axis, plane.normal());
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
    let mut moved = BRepBuilderAPITransform::with_shape(local_slab, trsf, true, false)
        .map_err(|cause| format!("flip side to cut slab transform: {cause}"))?;
    moved
        .shape()
        .cloned()
        .map_err(|cause| format!("flip side to cut transformed slab: {cause}"))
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
