// SPDX-License-Identifier: GPL-2.0-only
//! Detached rounded/rectangular machined Slot cuts with exact Boolean provenance.
use super::*;
use crate::{
    feature::slot::{ResolvedSlotSeat, SlotShape},
    identity::DerivedReferenceName,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Point3, Vector3};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIThruSections;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon,
    BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire,
};

const EXTEND_START_CLEARANCE: f64 = 0.4;

pub(in crate::kernel::prism::named) struct SlotRequest<'a> {
    pub feature: FeatureId,
    pub face: &'a [u8],
    pub axis: [[f64; 3]; 2],
    pub shape: SlotShape,
    pub length: f64,
    pub width: f64,
    pub rotation_deg: f64,
    pub depth: f64,
    pub seat: ResolvedSlotSeat,
    pub extend_start: bool,
}

impl NamedPrismSnapshot {
    pub(in crate::kernel::prism::named) fn slot_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &SlotRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        build_slot_candidate(
            self.blend_input_topology(history, document)?,
            history,
            document,
            request,
        )
    }
}

pub(super) fn build_slot_candidate(
    input: BlendInputTopology<'_>,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &SlotRequest<'_>,
) -> Result<BlendCandidate, String> {
    let tools = build_slot_tools(document, request, input.resolution)?;
    super::solid_boolean::build_boolean_candidate(
        input,
        history,
        document,
        tools,
        crate::feature::sketch_prism::PrismBoolean::Cut,
        "slot",
    )
    .map_err(|failure| failure.to_string())
}

/// Build the exact B-rep cut tools for a machined Slot (bore prism + optional seat).
pub(crate) fn build_slot_tools(
    document: DocumentGuid,
    request: &SlotRequest<'_>,
    resolution: Option<PrismResolution>,
) -> Result<Vec<super::solid_boolean::BooleanTool>, String> {
    validate_slot_dims(request.length, request.width, request.depth)?;
    let ext = if request.extend_start {
        EXTEND_START_CLEARANCE
    } else {
        0.0
    };
    let frame = slot_frame(request.axis, request.rotation_deg)?;
    let dims = (request.length, request.width, -ext, request.depth + ext);
    let bore = build_slot_prism_tool(document, request, &frame, dims, "slot", resolution)?;
    let mut tools = vec![bore];
    if let Some(seat) = build_seat_tool(document, request, &frame, ext, resolution)? {
        tools.push(seat);
    }
    Ok(tools)
}

fn validate_slot_dims(length: f64, width: f64, depth: f64) -> Result<(), String> {
    let valid = length.is_finite()
        && width.is_finite()
        && depth.is_finite()
        && length > 0.0
        && width > 0.0
        && depth > 0.0
        && length + crate::tolerances::DIRECTION_TOL >= width;
    if !valid {
        return Err(format!(
            "slot length {length}, width {width}, depth {depth}: expected positive dimensions with length >= width"
        ));
    }
    Ok(())
}

fn build_seat_tool(
    doc: DocumentGuid,
    req: &SlotRequest<'_>,
    frame: &SlotFrame,
    ext: f64,
    res: Option<PrismResolution>,
) -> Result<Option<super::solid_boolean::BooleanTool>, String> {
    match req.seat {
        ResolvedSlotSeat::None => Ok(None),
        ResolvedSlotSeat::Counterbore { width, depth }
        | ResolvedSlotSeat::Spotface { width, depth } => {
            build_counterbore_seat(doc, req, frame, (width, depth, ext), res).map(Some)
        }
        ResolvedSlotSeat::Countersink { width, angle_deg } => {
            build_countersink_seat(doc, req, frame, (width, angle_deg, ext), res).map(Some)
        }
    }
}

fn build_counterbore_seat(
    document: DocumentGuid,
    req: &SlotRequest<'_>,
    frame: &SlotFrame,
    (sw, sd, start_ext): (f64, f64, f64),
    resolution: Option<PrismResolution>,
) -> Result<super::solid_boolean::BooleanTool, String> {
    if sw <= req.width || sd <= 0.0 {
        return Err(format!(
            "slot seat width {sw}, depth {sd}: expected width > {} and positive depth",
            req.width
        ));
    }
    let seat_len = req.length + (sw - req.width);
    let dims = (seat_len, sw, -start_ext - 0.02, sd + start_ext + 0.02);
    build_slot_prism_tool(document, req, frame, dims, "slot-seat", resolution)
}

fn build_countersink_seat(
    doc: DocumentGuid,
    req: &SlotRequest<'_>,
    frame: &SlotFrame,
    (sw, angle_deg, ext): (f64, f64, f64),
    res: Option<PrismResolution>,
) -> Result<super::solid_boolean::BooleanTool, String> {
    validate_countersink(req.width, sw, angle_deg)?;
    let shape = loft_countersink_shape(frame, req, (sw, angle_deg, ext), res)?;
    let sources = name_shape_faces(&shape, doc, req.feature, req.face, "slot-seat")?;
    Ok(super::solid_boolean::BooleanTool {
        shape,
        sources,
        resolution: res,
    })
}

fn validate_countersink(width: f64, sw: f64, angle_deg: f64) -> Result<(), String> {
    if sw <= width || !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 180.0 {
        return Err(format!(
            "slot countersink width {sw}, angle {angle_deg}: expected width > {width} and angle in (0, 180)"
        ));
    }
    Ok(())
}

fn loft_countersink_shape(
    frame: &SlotFrame,
    req: &SlotRequest<'_>,
    (sw, angle_deg, ext): (f64, f64, f64),
    res: Option<PrismResolution>,
) -> Result<Shape, String> {
    let (top, bot) = countersink_wires(frame, req, (sw, angle_deg, ext))?;
    let tol = res.map_or(crate::tolerances::COARSE_SOLVER_TOL, |r| {
        r.maximum_tolerance
    });
    let mut loft = BRepOffsetAPIThruSections::new(true, true, tol);
    loft.add_wire(&top);
    loft.add_wire(&bot);
    loft.shape()
        .cloned()
        .map_err(|e| format!("slot countersink loft: {e}"))
}

fn countersink_wires(
    frame: &SlotFrame,
    req: &SlotRequest<'_>,
    (sw, angle_deg, ext): (f64, f64, f64),
) -> Result<
    (
        martensite_tkbrep::topods::Wire,
        martensite_tkbrep::topods::Wire,
    ),
    String,
> {
    let half_tan = (angle_deg * 0.5).to_radians().tan();
    let (cone_h, extra) = (((sw - req.width) * 0.5) / half_tan, ext + 0.02);
    let top_w = sw + 2.0 * extra * half_tan;
    let top_l = req.length + (top_w - req.width);
    let top = build_slot_wire(frame, req.shape, top_l, top_w, -extra)?;
    let bot = build_slot_wire(frame, req.shape, req.length, req.width, cone_h)?;
    Ok((top, bot))
}

struct SlotFrame {
    origin: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    z: [f64; 3],
}

impl SlotFrame {
    fn pt(&self, x: f64, y: f64, z: f64) -> Point3 {
        Point3::new(
            self.origin[0] + x * self.u[0] + y * self.v[0] + z * self.z[0],
            self.origin[1] + x * self.u[1] + y * self.v[1] + z * self.z[1],
            self.origin[2] + x * self.u[2] + y * self.v[2] + z * self.z[2],
        )
    }
}

fn slot_frame(axis: [[f64; 3]; 2], rotation_deg: f64) -> Result<SlotFrame, String> {
    let [origin, dir] = axis;
    let z_dir = Direction3::new(dir[0], dir[1], dir[2]).map_err(|e| e.to_string())?;
    let ax2 = Axis2::new(Point3::new(origin[0], origin[1], origin[2]), z_dir)
        .map_err(|e| e.to_string())?;
    let (u, v) = rotated_axes(ax2.x_direction(), ax2.y_direction(), rotation_deg);
    Ok(SlotFrame {
        origin,
        u,
        v,
        z: [z_dir.x(), z_dir.y(), z_dir.z()],
    })
}

fn rotated_axes(bu: Direction3, bv: Direction3, rotation_deg: f64) -> ([f64; 3], [f64; 3]) {
    let (s, c) = rotation_deg.to_radians().sin_cos();
    let (u0, v0) = ([bu.x(), bu.y(), bu.z()], [bv.x(), bv.y(), bv.z()]);
    let u = [0, 1, 2].map(|i| u0[i] * c + v0[i] * s);
    let v = [0, 1, 2].map(|i| -u0[i] * s + v0[i] * c);
    (u, v)
}

fn build_slot_prism_tool(
    document: DocumentGuid,
    req: &SlotRequest<'_>,
    frame: &SlotFrame,
    dims: (f64, f64, f64, f64),
    prefix: &str,
    resolution: Option<PrismResolution>,
) -> Result<super::solid_boolean::BooleanTool, String> {
    let solid = extrude_slot_wire(frame, req.shape, dims)?;
    let sources = name_shape_faces(&solid, document, req.feature, req.face, prefix)?;
    Ok(super::solid_boolean::BooleanTool {
        shape: solid,
        sources,
        resolution,
    })
}

fn extrude_slot_wire(
    frame: &SlotFrame,
    shape: SlotShape,
    (length, width, z_start, depth): (f64, f64, f64, f64),
) -> Result<Shape, String> {
    let wire = build_slot_wire(frame, shape, length, width, z_start)?;
    let face: Shape = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|e| format!("slot profile face: {e}"))?
        .face()
        .map_err(|e| format!("slot profile face: {e}"))?
        .into();
    let vec = Vector3::new(frame.z[0] * depth, frame.z[1] * depth, frame.z[2] * depth);
    BRepPrimAPIMakePrism::new(&face, vec, false, true)
        .map_err(|e| format!("slot prism: {e}"))?
        .shape()
        .cloned()
        .map_err(|e| format!("slot prism: {e}"))
}

fn build_slot_wire(
    frame: &SlotFrame,
    shape: SlotShape,
    length: f64,
    width: f64,
    z: f64,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let (hl, hw) = (length * 0.5, width * 0.5);
    match shape {
        SlotShape::Rectangular => build_rect_slot_wire(frame, hl, hw, z),
        SlotShape::Rounded => build_rounded_slot_wire(frame, hl, hw, z),
    }
}

fn build_rect_slot_wire(
    frame: &SlotFrame,
    hl: f64,
    hw: f64,
    z: f64,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for (x, y) in [(-hl, -hw), (hl, -hw), (hl, hw), (-hl, hw)] {
        poly.add_point(frame.pt(x, y, z))
            .map_err(|e| format!("slot rect point: {e}"))?;
    }
    poly.close().map_err(|e| format!("slot rect close: {e}"))?;
    poly.wire().map_err(|e| format!("slot rect wire: {e}"))
}

fn build_rounded_slot_wire(
    frame: &SlotFrame,
    hl: f64,
    hw: f64,
    z: f64,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let half_straight = (hl - hw).max(0.0);
    let z_dir = Direction3::new(frame.z[0], frame.z[1], frame.z[2]).map_err(|e| e.to_string())?;
    if half_straight <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return build_circle_slot_wire(frame, z_dir, hw, z);
    }
    build_stadium_slot_wire(frame, z_dir, half_straight, hw, z)
}

fn build_circle_slot_wire(
    frame: &SlotFrame,
    z_dir: Direction3,
    hw: f64,
    z: f64,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let ax = Axis2::new(frame.pt(0.0, 0.0, z), z_dir).map_err(|e| e.to_string())?;
    let circ = Circle3::new(ax, hw).map_err(|e| e.to_string())?;
    let edge = BRepBuilderAPIMakeEdge::from_circ(circ)
        .map_err(|e| format!("slot circle edge: {e}"))?
        .edge()
        .map_err(|e| format!("slot circle edge: {e}"))?;
    BRepBuilderAPIMakeWire::from_edge(&edge)
        .map_err(|e| format!("slot circle wire: {e}"))?
        .wire()
        .map_err(|e| format!("slot circle wire: {e}"))
}

fn build_stadium_slot_wire(
    frame: &SlotFrame,
    z_dir: Direction3,
    hs: f64,
    hw: f64,
    z: f64,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let (p_bl, p_br) = (frame.pt(-hs, -hw, z), frame.pt(hs, -hw, z));
    let (p_tr, p_tl) = (frame.pt(hs, hw, z), frame.pt(-hs, hw, z));
    let (c_r, c_l) = (frame.pt(hs, 0.0, z), frame.pt(-hs, 0.0, z));
    let edges = [
        make_line_edge(p_bl, p_br, "slot bottom edge")?,
        make_arc_edge(c_r, z_dir, hw, (p_br, p_tr), "slot right arc")?,
        make_line_edge(p_tr, p_tl, "slot top edge")?,
        make_arc_edge(c_l, z_dir, hw, (p_tl, p_bl), "slot left arc")?,
    ];
    wire_from_edges(&edges)
}

fn wire_from_edges(
    edges: &[martensite_tkbrep::topods::Edge],
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let mut wire = BRepBuilderAPIMakeWire::new();
    for edge in edges {
        wire.add_edge(edge)
            .map_err(|e| format!("slot stadium wire: {e}"))?;
    }
    wire.wire().map_err(|e| format!("slot stadium wire: {e}"))
}

fn make_line_edge(
    a: Point3,
    b: Point3,
    label: &str,
) -> Result<martensite_tkbrep::topods::Edge, String> {
    BRepBuilderAPIMakeEdge::from_points(a, b)
        .map_err(|e| format!("{label}: {e}"))?
        .edge()
        .map_err(|e| format!("{label}: {e}"))
}

fn make_arc_edge(
    center: Point3,
    z_dir: Direction3,
    radius: f64,
    (p0, p1): (Point3, Point3),
    label: &str,
) -> Result<martensite_tkbrep::topods::Edge, String> {
    let ax = Axis2::new(center, z_dir).map_err(|e| e.to_string())?;
    let circ = Circle3::new(ax, radius).map_err(|e| e.to_string())?;
    BRepBuilderAPIMakeEdge::from_circ_points(circ, p0, p1)
        .map_err(|e| format!("{label}: {e}"))?
        .edge()
        .map_err(|e| format!("{label}: {e}"))
}

fn name_shape_faces(
    shape: &Shape,
    document: DocumentGuid,
    feature: FeatureId,
    parent: &[u8],
    prefix: &str,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let faces = super::solid_boolean::entities(shape, ShapeEnum::Face)?;
    faces
        .into_iter()
        .enumerate()
        .map(|(idx, face)| {
            let role = format!("{prefix}-face-{idx}");
            let name =
                DerivedReferenceName::new(document, feature.0, 1, &role, &[parent.to_vec()])?
                    .encode()?;
            Ok((name, face))
        })
        .collect()
}
