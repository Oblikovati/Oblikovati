// SPDX-License-Identifier: GPL-2.0-only
//! Pure Martensite B-rep geometry builder for Part Modify Bend Part (#3918).
use crate::feature::bend_part::{BendDirection, BendSide, ResolvedBendPart};
use martensite_tkbo::{
    bop_algo::Operation,
    brep_algo_api::{BRepAlgoAPIBooleanOperation, BRepAlgoAPISplitter},
};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    bnd::BoundingBox3,
    gp::{Axis1, Direction3, Point3, Transform3},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeRevol;
use martensite_tktopalgo::{
    brep_bnd_lib::BRepBndLib,
    brep_builder_api::{
        BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon, BRepBuilderAPIMakeShape,
        BRepBuilderAPITransform,
    },
    brep_gprop::BRepGProp,
};

const CUT_PLANE_TOL: f64 = 1.0e-3;

struct BendFrame {
    origin: [f64; 3],
    u_line: [f64; 3],
    n_plane: [f64; 3],
    n_perp: [f64; 3],
}

/// Build a certified bent B-rep solid from `source` and `input`.
pub(super) fn build_bent_solid(source: &Shape, input: &ResolvedBendPart) -> Result<Shape, String> {
    let mut copier = crate::kernel::checked_shape::copy_shape(source, "bend part input")
        .map_err(|cause| cause.to_string())?;
    let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
    let frame = compute_bend_frame(input)?;
    let cut_surface = build_cut_plane(&copied, &frame)?;
    let halves = split_into_two_halves(&copied, &cut_surface, &frame)?;
    let cut_faces = collect_cut_faces(&halves.0, &frame)?;
    let axis_origin = bend_axis_origin(&cut_faces, &frame, input)?;
    let pieces = build_bend_pieces(&halves, &cut_faces, &frame, axis_origin, input)?;
    let fused = fuse_solids(&pieces)?;
    validate_bent_solid(&fused)?;
    Ok(fused)
}

fn bend_axis_origin(
    cut_faces: &[Shape],
    frame: &BendFrame,
    input: &ResolvedBendPart,
) -> Result<[f64; 3], String> {
    let (h_min, h_max) = cut_height_bounds(cut_faces, frame)?;
    let offset = match input.direction {
        BendDirection::Up => h_max + input.radius_cm,
        BendDirection::Down => h_min - input.radius_cm,
    };
    Ok(add(frame.origin, scale(frame.n_plane, offset)))
}

fn build_bend_pieces(
    (half_pos, half_neg): &(Shape, Shape),
    cut_faces: &[Shape],
    frame: &BendFrame,
    origin: [f64; 3],
    input: &ResolvedBendPart,
) -> Result<Vec<Shape>, String> {
    let dir_pos = bend_axis_dir(frame, input.direction);
    let (dir_neg, a) = (neg(dir_pos), input.angle_rad);
    match input.side {
        BendSide::First => bend_one_side((half_neg, half_pos), cut_faces, (origin, dir_pos, a)),
        BendSide::Second => bend_one_side((half_pos, half_neg), cut_faces, (origin, dir_neg, a)),
        BendSide::Both => bend_both_sides(
            (half_pos, half_neg),
            cut_faces,
            (origin, dir_pos, dir_neg),
            0.5 * a,
        ),
    }
}

fn bend_axis_dir(frame: &BendFrame, direction: BendDirection) -> [f64; 3] {
    if direction == BendDirection::Up {
        frame.u_line
    } else {
        neg(frame.u_line)
    }
}

fn bend_one_side(
    (fixed, moving): (&Shape, &Shape),
    cut_faces: &[Shape],
    (axis_origin, axis_dir, angle): ([f64; 3], [f64; 3], f64),
) -> Result<Vec<Shape>, String> {
    let axis = make_axis1(axis_origin, axis_dir)?;
    let mut pieces = Vec::with_capacity(2 + cut_faces.len());
    pieces.push(fixed.clone());
    for face in cut_faces {
        pieces.push(revolve_face_solid(face, axis, angle)?);
    }
    pieces.push(rotate_solid(moving, axis, angle)?);
    Ok(pieces)
}

fn bend_both_sides(
    (half_pos, half_neg): (&Shape, &Shape),
    cut_faces: &[Shape],
    (axis_origin, dir_pos, dir_neg): ([f64; 3], [f64; 3], [f64; 3]),
    half_angle: f64,
) -> Result<Vec<Shape>, String> {
    let axis_pos = make_axis1(axis_origin, dir_pos)?;
    let axis_neg = make_axis1(axis_origin, dir_neg)?;
    let mut pieces = Vec::with_capacity(2 + 2 * cut_faces.len());
    for face in cut_faces {
        pieces.push(revolve_face_solid(face, axis_pos, half_angle)?);
        pieces.push(revolve_face_solid(face, axis_neg, half_angle)?);
    }
    pieces.push(rotate_solid(half_pos, axis_pos, half_angle)?);
    pieces.push(rotate_solid(half_neg, axis_neg, half_angle)?);
    Ok(pieces)
}

fn revolve_face_solid(face: &Shape, axis: Axis1, angle: f64) -> Result<Shape, String> {
    let mut maker = BRepPrimAPIMakeRevol::new(face, axis, angle, true)
        .map_err(|cause| format!("bend part elbow revolve: {cause}"))?;
    if !maker.is_done() {
        return Err("bend part elbow revolve: revolution did not complete".into());
    }
    let shape = maker
        .shape()
        .cloned()
        .map_err(|cause| format!("bend part elbow shape: {cause}"))?;
    Ok(shape)
}

fn rotate_solid(solid: &Shape, axis: Axis1, angle: f64) -> Result<Shape, String> {
    let mut trsf = Transform3::default();
    trsf.set_rotation(axis, angle)
        .map_err(|cause| format!("bend part flange rotation: {cause}"))?;
    let mut moved = BRepBuilderAPITransform::with_shape(solid, trsf, true, false)
        .map_err(|cause| format!("bend part flange transform: {cause}"))?;
    moved
        .shape()
        .cloned()
        .map_err(|cause| format!("bend part rotated flange: {cause}"))
}

fn fuse_solids(pieces: &[Shape]) -> Result<Shape, String> {
    let Some((first, rest)) = pieces.split_first() else {
        return Err("bend part fuse: expected at least one solid piece".into());
    };
    let mut current = first.clone();
    for piece in rest {
        current = fuse_pair(current, piece.clone())?;
    }
    let solids = collect_shapes(&current, ShapeEnum::Solid)?;
    if solids.len() != 1 {
        return Err(format!(
            "bend part fuse produced {} solids: expected 1 contiguous bent solid",
            solids.len()
        ));
    }
    Ok(solids[0].clone())
}

fn fuse_pair(left: Shape, right: Shape) -> Result<Shape, String> {
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let (mut args, mut tools) = (List::default(), List::default());
    args.append(left);
    tools.append(right);
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_operation(Operation::Fuse);
    boolean
        .build()
        .map_err(|cause| format!("bend part fuse build: {cause}"))?;
    if !boolean.is_done() || boolean.has_errors() {
        return Err("bend part fuse: boolean fuse did not complete cleanly".into());
    }
    Ok(boolean.shape().clone())
}

fn validate_bent_solid(solid: &Shape) -> Result<(), String> {
    crate::kernel::checked_shape::require_geometry(solid, "bend part result")
        .map_err(|cause| cause.to_string())?;
    let props = crate::kernel::checked_shape::analytic_properties(solid, "bend part result")
        .map_err(|cause| cause.to_string())?;
    if !props.volume.is_finite() || props.volume <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "bend part volume {}: expected strictly positive solid volume",
            props.volume
        ));
    }
    Ok(())
}

fn compute_bend_frame(input: &ResolvedBendPart) -> Result<BendFrame, String> {
    let u_line = unit(sub(input.line_end, input.line_start), "bend line direction")?;
    let n_plane = unit(input.plane_normal, "bend sketch plane normal")?;
    let n_perp = unit(cross(n_plane, u_line), "bend plane normal")?;
    Ok(BendFrame {
        origin: input.line_start,
        u_line,
        n_plane,
        n_perp,
    })
}

fn build_cut_plane(body: &Shape, frame: &BendFrame) -> Result<Shape, String> {
    let corners = cut_plane_corners(body, frame)?;
    make_cut_plane_face(corners)
}

fn cut_plane_corners(body: &Shape, frame: &BendFrame) -> Result<[[f64; 3]; 4], String> {
    let [xmin, ymin, zmin, xmax, ymax, zmax] = body_bbox(body)?;
    let center = [
        0.5 * (xmin + xmax),
        0.5 * (ymin + ymax),
        0.5 * (zmin + zmax),
    ];
    let diag = ((xmax - xmin).powi(2) + (ymax - ymin).powi(2) + (zmax - zmin).powi(2)).sqrt();
    let ext = (diag * 2.5).max(10.0);
    let d = dot(sub(center, frame.origin), frame.n_perp);
    let anchor = sub(center, scale(frame.n_perp, d));
    Ok([(-ext, -ext), (ext, -ext), (ext, ext), (-ext, ext)]
        .map(|(u, v)| add(add(anchor, scale(frame.u_line, u)), scale(frame.n_plane, v))))
}

fn body_bbox(body: &Shape) -> Result<[f64; 6], String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(body, &mut bounds, false, false)
        .map_err(|cause| format!("bend part bounds: {cause}"))?;
    bounds
        .get()
        .map_err(|cause| format!("bend part bounds extent: {cause}"))
}

fn make_cut_plane_face(corners: [[f64; 3]; 4]) -> Result<Shape, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for corner in corners {
        poly.add_point(Point3::new(corner[0], corner[1], corner[2]))
            .map_err(|cause| format!("bend part cut corner: {cause}"))?;
    }
    poly.close()
        .map_err(|cause| format!("bend part cut wire close: {cause}"))?;
    let wire = poly
        .wire()
        .map_err(|cause| format!("bend part cut wire: {cause}"))?;
    let mut face = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| format!("bend part cut face: {cause}"))?;
    face.shape()
        .cloned()
        .map_err(|cause| format!("bend part cut face shape: {cause}"))
}

fn split_into_two_halves(
    body: &Shape,
    cut_surface: &Shape,
    frame: &BendFrame,
) -> Result<(Shape, Shape), String> {
    let solids = run_bend_splitter(body, cut_surface)?;
    partition_bend_halves(solids, frame)
}

fn run_bend_splitter(body: &Shape, cut_surface: &Shape) -> Result<Vec<Shape>, String> {
    let mut splitter = BRepAlgoAPISplitter::new();
    let (mut args, mut tools) = (List::default(), List::default());
    args.append(body.clone());
    tools.append(cut_surface.clone());
    splitter.set_arguments(&args);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|cause| format!("bend part split build: {cause}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("bend part split: BRepAlgoAPISplitter did not complete without errors".into());
    }
    require_two_split_solids(splitter.shape())
}

fn require_two_split_solids(shape: &Shape) -> Result<Vec<Shape>, String> {
    let solids = collect_shapes(shape, ShapeEnum::Solid)?;
    if solids.len() != 2 {
        let n = solids.len();
        return Err(format!(
            "bend part split produced {n} solids: bend line must divide the target solid into 2 halves"
        ));
    }
    Ok(solids)
}

fn partition_bend_halves(solids: Vec<Shape>, frame: &BendFrame) -> Result<(Shape, Shape), String> {
    let (mut pos, mut neg_half) = (None, None);
    for solid in solids {
        let props = crate::kernel::checked_shape::analytic_properties(&solid, "bend part half")
            .map_err(|cause| cause.to_string())?;
        if dot(sub(props.centroid, frame.origin), frame.n_perp) >= 0.0 {
            pos = Some(solid);
        } else {
            neg_half = Some(solid);
        }
    }
    match (pos, neg_half) {
        (Some(p), Some(n)) => Ok((p, n)),
        _ => Err("bend part split: expected one solid half on each side of the bend plane".into()),
    }
}

fn collect_cut_faces(half: &Shape, frame: &BendFrame) -> Result<Vec<Shape>, String> {
    let mut on_plane = Vec::new();
    for face in collect_shapes(half, ShapeEnum::Face)? {
        if face_on_cut_plane(&face, frame)? {
            on_plane.push(face);
        }
    }
    if on_plane.is_empty() {
        return Err(
            "bend part: could not locate planar cross-section face on the bend plane".into(),
        );
    }
    Ok(on_plane)
}

fn face_on_cut_plane(face: &Shape, frame: &BendFrame) -> Result<bool, String> {
    let mut gprops = GProps::default();
    BRepGProp::surface_properties(face, &mut gprops, false, false)
        .map_err(|cause| format!("bend part face props: {cause}"))?;
    let c = gprops.centre_of_mass();
    if dot(sub([c.x(), c.y(), c.z()], frame.origin), frame.n_perp).abs() > CUT_PLANE_TOL {
        return Ok(false);
    }
    all_vertices_on_plane(face, frame)
}

fn all_vertices_on_plane(face: &Shape, frame: &BendFrame) -> Result<bool, String> {
    let verts = collect_shapes(face, ShapeEnum::Vertex)?;
    Ok(!verts.is_empty()
        && verts.iter().all(|v| {
            topods::vertex(v)
                .ok()
                .and_then(|vert| BRepTool::pnt(&vert).ok())
                .is_some_and(|pt| {
                    dot(sub([pt.x(), pt.y(), pt.z()], frame.origin), frame.n_perp).abs()
                        <= CUT_PLANE_TOL
                })
        }))
}

fn cut_height_bounds(faces: &[Shape], frame: &BendFrame) -> Result<(f64, f64), String> {
    let mut h_min = f64::INFINITY;
    let mut h_max = f64::NEG_INFINITY;
    for face in faces {
        for v in collect_shapes(face, ShapeEnum::Vertex)? {
            let vert = topods::vertex(&v).map_err(|cause| cause.to_string())?;
            let pt = BRepTool::pnt(&vert).map_err(|cause| cause.to_string())?;
            let h = dot(sub([pt.x(), pt.y(), pt.z()], frame.origin), frame.n_plane);
            h_min = h_min.min(h);
            h_max = h_max.max(h);
        }
    }
    if !h_min.is_finite()
        || !h_max.is_finite()
        || h_max <= h_min + crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Err("bend part: cross-section has degenerate thickness along sketch normal".into());
    }
    Ok((h_min, h_max))
}

fn collect_shapes(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|cause| cause.to_string())?;
    let mut out = Vec::with_capacity(map.extent());
    for idx in 1..=map.extent() {
        out.push(
            map.find_key(idx)
                .cloned()
                .map_err(|cause| cause.to_string())?,
        );
    }
    Ok(out)
}

fn make_axis1(origin: [f64; 3], dir: [f64; 3]) -> Result<Axis1, String> {
    let d = Direction3::new(dir[0], dir[1], dir[2])
        .map_err(|cause| format!("bend part axis direction: {cause}"))?;
    Ok(Axis1::new(Point3::new(origin[0], origin[1], origin[2]), d))
}

use crate::vec3::add;
use crate::vec3::sub;
fn neg(a: [f64; 3]) -> [f64; 3] {
    [-a[0], -a[1], -a[2]]
}
use crate::vec3::cross;
use crate::vec3::dot;
use crate::vec3::scale;
fn unit(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    let len = dot(v, v).sqrt();
    if !len.is_finite() || len <= crate::tolerances::DIRECTION_TOL {
        return Err(format!("bend part {label}: expected a nonzero vector"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}
