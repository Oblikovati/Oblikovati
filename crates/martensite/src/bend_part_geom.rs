// SPDX-License-Identifier: GPL-2.0-only
//! Pure Martensite B-rep geometry builder for Part Modify Bend Part (#3918).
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
use oblikovati_model::feature::bend_part::{BendDirection, BendSide, ResolvedBendPart};

const CUT_PLANE_TOL: f64 = 1.0e-3;

struct BendFrame {
    origin: [f64; 3],
    u_line: [f64; 3],
    n_plane: [f64; 3],
    n_perp: [f64; 3],
}

/// Build a certified bent B-rep solid from `source` and `input`.
pub(super) fn build_bent_solid(source: &Shape, input: &ResolvedBendPart) -> Result<Shape, String> {
    let mut copier = crate::checked_shape::copy_shape(source, "bend part input")
        .map_err(|cause| cause.to_string())?;
    let copied = copier.shape().map_err(|cause| cause.to_string())?.clone();
    let frame = compute_bend_frame(input)?;
    let cut_surface = build_cut_plane(&copied, &frame)?;
    let (half_pos, half_neg) = split_into_two_halves(&copied, &cut_surface, &frame)?;

    let cut_faces = collect_cut_faces(&half_pos, &frame)?;
    let (h_min, h_max) = cut_height_bounds(&cut_faces, &frame)?;
    let axis_origin = match input.direction {
        BendDirection::Up => add(frame.origin, scale(frame.n_plane, h_max + input.radius_cm)),
        BendDirection::Down => add(frame.origin, scale(frame.n_plane, h_min - input.radius_cm)),
    };

    let pieces = match input.side {
        BendSide::First => {
            let axis_dir = match input.direction {
                BendDirection::Up => frame.u_line,
                BendDirection::Down => neg(frame.u_line),
            };
            bend_one_side(
                &half_neg,
                &half_pos,
                &cut_faces,
                axis_origin,
                axis_dir,
                input.angle_rad,
            )?
        }
        BendSide::Second => {
            let axis_dir = match input.direction {
                BendDirection::Up => neg(frame.u_line),
                BendDirection::Down => frame.u_line,
            };
            bend_one_side(
                &half_pos,
                &half_neg,
                &cut_faces,
                axis_origin,
                axis_dir,
                input.angle_rad,
            )?
        }
        BendSide::Both => {
            let half_angle = 0.5 * input.angle_rad;
            let (dir_pos, dir_neg) = match input.direction {
                BendDirection::Up => (frame.u_line, neg(frame.u_line)),
                BendDirection::Down => (neg(frame.u_line), frame.u_line),
            };
            bend_both_sides(
                &half_pos,
                &half_neg,
                &cut_faces,
                axis_origin,
                dir_pos,
                dir_neg,
                half_angle,
            )?
        }
    };

    let fused = fuse_solids(&pieces)?;
    validate_bent_solid(&fused)?;
    Ok(fused)
}

fn bend_one_side(
    fixed: &Shape,
    moving: &Shape,
    cut_faces: &[Shape],
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    angle: f64,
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
    half_pos: &Shape,
    half_neg: &Shape,
    cut_faces: &[Shape],
    axis_origin: [f64; 3],
    dir_pos: [f64; 3],
    dir_neg: [f64; 3],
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
        let mut boolean = BRepAlgoAPIBooleanOperation::new();
        let mut args = List::default();
        args.append(current);
        let mut tools = List::default();
        tools.append(piece.clone());
        boolean.set_arguments(&args);
        boolean.set_tools(&tools);
        boolean.set_operation(Operation::Fuse);
        boolean
            .build()
            .map_err(|cause| format!("bend part fuse build: {cause}"))?;
        if !boolean.is_done() || boolean.has_errors() {
            return Err("bend part fuse: boolean fuse did not complete cleanly".into());
        }
        current = boolean.shape().clone();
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

fn validate_bent_solid(solid: &Shape) -> Result<(), String> {
    crate::checked_shape::require_geometry(solid, "bend part result")
        .map_err(|cause| cause.to_string())?;
    let props = crate::checked_shape::analytic_properties(solid, "bend part result")
        .map_err(|cause| cause.to_string())?;
    if !props.volume.is_finite() || props.volume <= 1.0e-6 {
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
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(body, &mut bounds, false, false)
        .map_err(|cause| format!("bend part bounds: {cause}"))?;
    let [xmin, ymin, zmin, xmax, ymax, zmax] = bounds
        .get()
        .map_err(|cause| format!("bend part bounds extent: {cause}"))?;
    let center = [
        0.5 * (xmin + xmax),
        0.5 * (ymin + ymax),
        0.5 * (zmin + zmax),
    ];
    let diag = ((xmax - xmin).powi(2) + (ymax - ymin).powi(2) + (zmax - zmin).powi(2)).sqrt();
    let extent = (diag * 2.5).max(10.0);
    let signed = dot(sub(center, frame.origin), frame.n_perp);
    let anchor = sub(center, scale(frame.n_perp, signed));
    let corners = [
        add(
            add(anchor, scale(frame.u_line, -extent)),
            scale(frame.n_plane, -extent),
        ),
        add(
            add(anchor, scale(frame.u_line, extent)),
            scale(frame.n_plane, -extent),
        ),
        add(
            add(anchor, scale(frame.u_line, extent)),
            scale(frame.n_plane, extent),
        ),
        add(
            add(anchor, scale(frame.u_line, -extent)),
            scale(frame.n_plane, extent),
        ),
    ];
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
    let mut splitter = BRepAlgoAPISplitter::new();
    let mut args = List::default();
    args.append(body.clone());
    let mut tools = List::default();
    tools.append(cut_surface.clone());
    splitter.set_arguments(&args);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|cause| format!("bend part split build: {cause}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("bend part split: BRepAlgoAPISplitter did not complete without errors".into());
    }
    let solids = collect_shapes(splitter.shape(), ShapeEnum::Solid)?;
    if solids.len() != 2 {
        return Err(format!(
            "bend part split produced {} solids: bend line must divide the target solid into 2 halves",
            solids.len()
        ));
    }
    let mut pos: Option<Shape> = None;
    let mut neg_half: Option<Shape> = None;
    for solid in solids {
        let props = crate::checked_shape::analytic_properties(&solid, "bend part half")
            .map_err(|cause| cause.to_string())?;
        let signed = dot(sub(props.centroid, frame.origin), frame.n_perp);
        if signed >= 0.0 {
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
    let faces = collect_shapes(half, ShapeEnum::Face)?;
    let mut on_plane = Vec::new();
    for face in faces {
        let mut gprops = GProps::default();
        BRepGProp::surface_properties(&face, &mut gprops, false, false)
            .map_err(|cause| format!("bend part face props: {cause}"))?;
        let center = gprops.centre_of_mass();
        let dist = dot(
            sub([center.x(), center.y(), center.z()], frame.origin),
            frame.n_perp,
        )
        .abs();
        if dist > CUT_PLANE_TOL {
            continue;
        }
        let verts = collect_shapes(&face, ShapeEnum::Vertex)?;
        if verts.is_empty() {
            continue;
        }
        let all_on_plane = verts.iter().all(|v| {
            topods::vertex(v)
                .ok()
                .and_then(|vert| BRepTool::pnt(&vert).ok())
                .is_some_and(|pt| {
                    dot(sub([pt.x(), pt.y(), pt.z()], frame.origin), frame.n_perp).abs()
                        <= CUT_PLANE_TOL
                })
        });
        if all_on_plane {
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
    if !h_min.is_finite() || !h_max.is_finite() || h_max <= h_min + 1.0e-6 {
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

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn neg(a: [f64; 3]) -> [f64; 3] {
    [-a[0], -a[1], -a[2]]
}
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    let len = dot(v, v).sqrt();
    if !len.is_finite() || len <= 1.0e-9 {
        return Err(format!("bend part {label}: expected a nonzero vector"));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}
