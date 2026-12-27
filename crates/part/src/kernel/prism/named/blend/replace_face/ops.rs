// SPDX-License-Identifier: GPL-2.0-only
//! Planar extension/trimming and general surface splitting operations for Replace Face (#3918).
use super::super::replace_face_geom::{
    box_center, box_diagonal, boxes_overlap_in_tangent_plane, build_large_plane_face,
    combined_bounds, dot, projected_extent, shape_bounds, signed_plane_distances,
    solid_center_of_mass, sub,
};
use super::super::thicken_offset_chain::{collect_shapes, ensure_positive_solid, translate_shape};
use martensite_tkbo::{
    bop_algo::Operation,
    brep_algo_api::{BRepAlgoAPIBooleanOperation, BRepAlgoAPISplitter},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Vector3;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

pub(super) fn replace_planar_faces(
    body: &Shape,
    existing: &[Shape],
    new_faces: &[Shape],
    (n_old, p_new, n_new): ([f64; 3], [f64; 3], [f64; 3]),
) -> Result<Shape, String> {
    let (align, t_min, t_max) = validate_planar_overlap(existing, new_faces, n_old, p_new, n_new)?;
    let body_box = shape_bounds(body)?;
    let span_n = projected_extent(body_box, n_old);
    if align > 0.9999 && t_min > crate::tolerances::CONFUSION_TOL {
        return fuse_outward_prisms(body, existing, n_old, 0.5 * (t_min + t_max), span_n);
    }
    let working = extend_body_if_needed(body, existing, n_old, t_max, body_box, span_n)?;
    let cutter = build_large_plane_face(
        p_new,
        n_new,
        box_diagonal(body_box) * 2.5 + t_max.abs() + 1.0,
    )?;
    split_and_keep_interior(&working, &cutter, p_new, n_new)
}

fn validate_planar_overlap(
    existing_faces: &[Shape],
    new_faces: &[Shape],
    n_old: [f64; 3],
    p_new: [f64; 3],
    n_new: [f64; 3],
) -> Result<(f64, f64, f64), String> {
    let alignment = dot(n_old, n_new);
    if alignment < 0.05 {
        return Err("Create Replace Face feature failed: replacement plane is nearly perpendicular to the existing face".into());
    }
    let existing_box = combined_bounds(existing_faces)?;
    if !boxes_overlap_in_tangent_plane(existing_box, combined_bounds(new_faces)?, n_old) {
        return Err("Create Replace Face feature failed: replacement surface does not overlap the selected face".into());
    }
    let (t_min, t_max) = signed_plane_distances(existing_box, p_new, n_new, alignment);
    check_not_coplanar(t_min, t_max)?;
    Ok((alignment, t_min, t_max))
}

fn check_not_coplanar(t_min: f64, t_max: f64) -> Result<(), String> {
    let tol = crate::tolerances::CONFUSION_TOL;
    if t_min.abs() < tol && t_max.abs() < tol {
        return Err(
            "Create Replace Face feature failed: replacement surface is coplanar with the selected face"
                .into(),
        );
    }
    Ok(())
}

fn extend_body_if_needed(
    body: &Shape,
    existing_faces: &[Shape],
    n_old: [f64; 3],
    t_max: f64,
    body_box: [f64; 6],
    body_span_n: f64,
) -> Result<Shape, String> {
    if t_max <= crate::tolerances::CONFUSION_TOL {
        return Ok(body.clone());
    }
    let ext = t_max + (box_diagonal(body_box) * 0.25).max(0.25);
    fuse_outward_prisms(body, existing_faces, n_old, ext, body_span_n)
}

fn fuse_outward_prisms(
    body: &Shape,
    existing_faces: &[Shape],
    normal: [f64; 3],
    distance: f64,
    body_span_n: f64,
) -> Result<Shape, String> {
    let embed = (distance * 0.25)
        .min(0.01)
        .min((body_span_n * 0.15).max(1.0e-4));
    let mut current = ensure_positive_solid(body.clone(), "replace face target")?;
    for face in existing_faces {
        let prism = make_extension_prism(face, normal, distance, embed)?;
        current = fuse_shapes(current, prism)?;
    }
    Ok(current)
}

fn make_extension_prism(
    face: &Shape,
    normal: [f64; 3],
    distance: f64,
    embed: f64,
) -> Result<Shape, String> {
    let shift = [-normal[0] * embed, -normal[1] * embed, -normal[2] * embed];
    let shifted = translate_shape(face, shift)?;
    let len = distance + embed;
    let vec = Vector3::new(normal[0] * len, normal[1] * len, normal[2] * len);
    let mut prism = BRepPrimAPIMakePrism::new(&shifted, vec, true, true)
        .map_err(|cause| format!("Create Replace Face feature failed: {cause}"))?;
    let shape = prism
        .shape()
        .map_err(|cause| format!("Create Replace Face feature failed: {cause}"))?
        .clone();
    ensure_positive_solid(shape, "replace face extension")
}

fn fuse_shapes(current: Shape, tool: Shape) -> Result<Shape, String> {
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let (mut args, mut tools) = (List::default(), List::default());
    args.append(current);
    tools.append(tool);
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_operation(Operation::Fuse);
    boolean
        .build()
        .map_err(|cause| format!("Create Replace Face feature failed: {cause}"))?;
    if !boolean.is_done() || boolean.has_errors() {
        return Err("Create Replace Face feature failed: solid extension Fuse failed".into());
    }
    ensure_positive_solid(boolean.shape().clone(), "replace face fused solid")
}

fn run_splitter(
    body: &Shape,
    tool_shapes: &[Shape],
    build_err: &str,
    intersect_err: &str,
) -> Result<Vec<Shape>, String> {
    let splitter = execute_replace_splitter(body, tool_shapes, build_err)?;
    let pieces = collect_shapes(splitter.shape(), ShapeEnum::Solid)?;
    if pieces.len() < 2 {
        return Err(intersect_err.into());
    }
    Ok(pieces)
}

fn execute_replace_splitter(
    body: &Shape,
    tool_shapes: &[Shape],
    build_err: &str,
) -> Result<BRepAlgoAPISplitter, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    splitter.set_arguments(&shape_list(std::slice::from_ref(body)));
    splitter.set_tools(&shape_list(tool_shapes));
    splitter
        .build()
        .map_err(|c| format!("Create Replace Face feature failed: {c}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err(build_err.into());
    }
    Ok(splitter)
}

fn shape_list(shapes: &[Shape]) -> List<Shape> {
    let mut list = List::default();
    for s in shapes {
        list.append(s.clone());
    }
    list
}

fn split_and_keep_interior(
    solid: &Shape,
    cutter: &Shape,
    p_new: [f64; 3],
    n_new: [f64; 3],
) -> Result<Shape, String> {
    let build_err = "Create Replace Face feature failed: replacement plane did not split the solid";
    let hit_err =
        "Create Replace Face feature failed: replacement plane does not intersect the target solid";
    let pieces = run_splitter(solid, std::slice::from_ref(cutter), build_err, hit_err)?;
    select_interior_piece(pieces, p_new, n_new)
}

fn select_interior_piece(
    pieces: Vec<Shape>,
    p_new: [f64; 3],
    n_new: [f64; 3],
) -> Result<Shape, String> {
    for piece in pieces {
        let Ok(candidate) = ensure_positive_solid(piece, "replace face trimmed solid") else {
            continue;
        };
        if dot(sub(solid_center_of_mass(&candidate)?, p_new), n_new)
            < -crate::tolerances::CONFUSION_TOL
        {
            return Ok(candidate);
        }
    }
    Err(
        "Create Replace Face feature failed: replacement surface eliminates the target solid"
            .into(),
    )
}

pub(super) fn replace_general_faces_by_split(
    body: &Shape,
    existing_faces: &[Shape],
    new_faces: &[Shape],
) -> Result<Shape, String> {
    let pieces = run_splitter(
        body,
        new_faces,
        "Create Replace Face feature failed: replacement surface cannot trim the target solid",
        "Create Replace Face feature failed: replacement surface does not intersect the target solid",
    )?;
    let existing_center = box_center(combined_bounds(existing_faces)?);
    select_farthest_solid(pieces, existing_center)
}

fn select_farthest_solid(pieces: Vec<Shape>, existing_center: [f64; 3]) -> Result<Shape, String> {
    let mut best: Option<(f64, Shape)> = None;
    for piece in pieces {
        let Ok(candidate) = ensure_positive_solid(piece, "replace face candidate") else {
            continue;
        };
        let delta = sub(solid_center_of_mass(&candidate)?, existing_center);
        let dist2 = dot(delta, delta);
        if best.as_ref().is_none_or(|(best_d, _)| dist2 > *best_d) {
            best = Some((dist2, candidate));
        }
    }
    best.map(|(_, solid)| solid).ok_or_else(|| {
        "Create Replace Face feature failed: no valid solid remained after replacement".into()
    })
}
