// SPDX-License-Identifier: GPL-2.0-only
//! Build and check a Loft body from its authored circle sections.
use crate::feature::sketch_loft::{ResolvedLoftCircle, ResolvedSketchLoft, SketchLoftOutput};
use crate::kernel::{
    EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
    EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{Edge, Shape},
};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis2, Circle3, Direction3, Point3};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPIThruSections;
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape, BRepBuilderAPIMakeWire,
};

#[path = "loft_conditioned.rs"]
mod conditioned;
#[path = "loft_profiles.rs"]
mod profiles;
pub(crate) use profiles::{ProfileLoftCandidate, build_profile_loft};

pub(crate) struct LoftCandidate {
    pub(crate) shape: Shape,
    pub(crate) history: LoftTopology,
    pub(crate) resolution: PrismResolution,
    pub(crate) achieved: PrismAchievedTolerance,
}

pub(crate) enum LoftTopology {
    Solid { caps: [Shape; 2], wall: Shape },
    Surface { trims: [Shape; 2], wall: Shape },
}

pub(crate) fn build_loft(
    input: &ResolvedSketchLoft,
    policy: PrismResolutionPolicy,
) -> Result<LoftCandidate, EvaluationFailure> {
    let [first, last] = &input.sections;
    let (sep, res) = loft_separation_and_resolution(first, last, policy)?;
    require_center_line(input, res.weld)?;
    if let Some(cond) = input.takeoff {
        return build_conditioned_loft(input, first, last, cond, sep, res);
    }
    build_unconditioned_loft(input, res)
}

fn build_unconditioned_loft(
    input: &ResolvedSketchLoft,
    resolution: PrismResolution,
) -> Result<LoftCandidate, EvaluationFailure> {
    let (first_edge, placed_edge, last_edge) = build_section_edges(input)?;
    let solid = input.output == SketchLoftOutput::Solid;
    let edges: Vec<&Edge> = std::iter::once(&first_edge)
        .chain(placed_edge.as_ref())
        .chain([&last_edge])
        .collect();
    let (mut maker, shape) = run_thru_sections(&edges, solid, resolution.maximum_tolerance)?;
    let achieved = validate_loft_shape(&shape, solid, resolution)?;
    let history = build_loft_history(&mut maker, &shape, &edges, solid)?;
    Ok(LoftCandidate {
        shape,
        history,
        resolution,
        achieved,
    })
}

fn loft_separation_and_resolution(
    first: &ResolvedLoftCircle,
    last: &ResolvedLoftCircle,
    policy: PrismResolutionPolicy,
) -> Result<(f64, PrismResolution), EvaluationFailure> {
    let separation = pt_dist(first.center, last.center);
    let size = separation.max(2. * first.radius.max(last.radius));
    let resolution = policy.for_size(size).map_err(|cause| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("loft resolution: {cause}"),
        )
    })?;
    Ok((separation, resolution))
}

fn build_conditioned_loft(
    input: &ResolvedSketchLoft,
    first: &ResolvedLoftCircle,
    last: &ResolvedLoftCircle,
    condition: crate::feature::sketch_loft::LoftTakeoffCondition,
    separation: f64,
    resolution: PrismResolution,
) -> Result<LoftCandidate, EvaluationFailure> {
    if input.output != SketchLoftOutput::Surface
        || input.center_line.is_some()
        || input.placed.is_some()
    {
        return Err(Phase::Profile.refused(
            Kind::Unsupported,
            Entity::Body,
            "A weighted takeoff requires a two-section Loft surface without a guide.".into(),
        ));
    }
    conditioned::build(first, last, condition, separation, resolution)
}

fn build_section_edges(
    input: &ResolvedSketchLoft,
) -> Result<(Edge, Option<Edge>, Edge), EvaluationFailure> {
    let [first, last] = &input.sections;
    let placed_edge = input
        .placed_circle()
        .map(|s| {
            native_circle(s.center, s.normal, s.x_direction, s.radius)
                .map_err(|cause| native(Phase::Profile, "placed section circle", cause))
        })
        .transpose()?;
    Ok((circle(first)?, placed_edge, circle(last)?))
}

fn run_thru_sections(
    edges: &[&Edge],
    solid: bool,
    tolerance: f64,
) -> Result<(BRepOffsetAPIThruSections, Shape), EvaluationFailure> {
    let mut maker = BRepOffsetAPIThruSections::new(solid, false, tolerance);
    maker.set_mutable_input(!solid);
    for edge in edges {
        let wire = BRepBuilderAPIMakeWire::from_edge(edge)
            .and_then(|maker| maker.wire())
            .map_err(|cause| native(Phase::Profile, "section wire", cause))?;
        maker.add_wire(&wire);
    }
    let shape = maker
        .shape()
        .cloned()
        .map_err(|cause| native(Phase::Loft, "result body", cause))?;
    Ok((maker, shape))
}

fn validate_loft_shape(
    shape: &Shape,
    solid: bool,
    resolution: PrismResolution,
) -> Result<PrismAchievedTolerance, EvaluationFailure> {
    require_body_kind(shape, solid)?;
    crate::kernel::checked_shape::require_geometry(shape, "loft result")?;
    crate::kernel::checked_shape::measured_tolerances(shape, resolution.maximum_tolerance, "loft")
}

fn build_loft_history(
    maker: &mut BRepOffsetAPIThruSections,
    shape: &Shape,
    edges: &[&Edge],
    solid: bool,
) -> Result<LoftTopology, EvaluationFailure> {
    let wall = unified_loft_wall(maker, edges)?;
    if solid {
        let caps = [
            maker.first_shape().as_ref().clone(),
            maker.last_shape().as_ref().clone(),
        ];
        verify_faces(shape, &[&caps[0], &caps[1], &wall])?;
        return Ok(LoftTopology::Solid { caps, wall });
    }
    verify_faces(shape, &[&wall])?;
    let trims = surface_trims(shape, [edges[0].as_ref(), edges[edges.len() - 1].as_ref()])?;
    Ok(LoftTopology::Surface { trims, wall })
}

fn unified_loft_wall(
    maker: &mut BRepOffsetAPIThruSections,
    edges: &[&Edge],
) -> Result<Shape, EvaluationFailure> {
    let first_wall = wall(maker, edges[0])?;
    for edge in &edges[1..] {
        if !first_wall.is_same(&wall(maker, edge)?) {
            return Err(history_failure("each section must generate the same wall"));
        }
    }
    Ok(first_wall)
}

/// Verify periodicity on the native guide used by a Closed Loop draft. Example: `check_loft_guide_closure(&draft)?`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn check_loft_guide_closure(input: &ResolvedSketchLoft) -> Result<(), EvaluationFailure> {
    let path = input.center_line.as_ref().ok_or_else(|| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            "Closed Loop requires a periodic Center Line.".into(),
        )
    })?;
    let wire = center_line_wire(path.endpoints)?;
    if BRepTool::is_closed(wire.as_ref())
        .map_err(|c| native(Phase::Validation, "Center Line closure", c))?
    {
        return Ok(());
    }
    Err(Phase::Profile.refused(
        Kind::InvalidInput,
        Entity::SketchEntity(path.source.line.0),
        format!("Closed Loop requires a periodic Center Line. Sketch line {:?} has distinct start and end points.", path.source.line),
    ))
}

fn center_line_wire(
    [[x1, y1, z1], [x2, y2, z2]]: [[f64; 3]; 2],
) -> Result<martensite_tkbrep::topods::Wire, EvaluationFailure> {
    let edge =
        BRepBuilderAPIMakeEdge::from_points(Point3::new(x1, y1, z1), Point3::new(x2, y2, z2))
            .and_then(|maker| maker.edge())
            .map_err(|cause| native(Phase::Profile, "Center Line edge", cause))?;
    BRepBuilderAPIMakeWire::from_edge(&edge)
        .and_then(|maker| maker.wire())
        .map_err(|cause| native(Phase::Profile, "Center Line wire", cause))
}

fn require_center_line(
    input: &ResolvedSketchLoft,
    tolerance: f64,
) -> Result<(), EvaluationFailure> {
    let Some(path) = &input.center_line else {
        return Ok(());
    };
    let [first, last] = &input.sections;
    let [start, end] = path.endpoints;
    let ordered = pt_dist(first.center, start).max(pt_dist(last.center, end));
    let reversed = pt_dist(first.center, end).max(pt_dist(last.center, start));
    if pt_dist(start, end) <= tolerance || ordered.min(reversed) > tolerance {
        return Err(Phase::Profile.refused(
            Kind::InvalidInput, Entity::SketchEntity(path.source.line.0),
            format!("Loft center line {:?}: expected a nondegenerate segment connecting both section centers within {tolerance}", path.endpoints),
        ));
    }
    Ok(())
}

fn pt_dist(left: [f64; 3], right: [f64; 3]) -> f64 {
    left.into_iter()
        .zip(right)
        .map(|(a, b)| a - b)
        .fold(0.0_f64, f64::hypot)
}

fn require_body_kind(shape: &Shape, solid: bool) -> Result<(), EvaluationFailure> {
    let actual = shape
        .shape_type()
        .map_err(|c| native(Phase::Validation, "body type", c))?;
    let expected = if solid {
        ShapeEnum::Solid
    } else {
        ShapeEnum::Shell
    };
    if actual != expected {
        let msg = format!("loft result {actual:?}: expected {expected:?}");
        return Err(Phase::Validation.refused(Kind::InvalidResult, Entity::Body, msg));
    }
    if !solid {
        require_open_shell(shape)?;
    }
    Ok(())
}

fn require_open_shell(shape: &Shape) -> Result<(), EvaluationFailure> {
    if BRepTool::is_closed(shape).map_err(|c| native(Phase::Validation, "shell closure", c))? {
        return Err(Phase::Validation.refused(
            Kind::InvalidResult,
            Entity::Body,
            "loft: expected an open shell".into(),
        ));
    }
    Ok(())
}

fn verify_faces(shape: &Shape, sources: &[&Shape]) -> Result<(), EvaluationFailure> {
    let actual = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| native(Phase::History, "result faces", cause))?
        .collect::<Vec<_>>();
    if actual.len() != sources.len()
        || actual
            .iter()
            .any(|face| sources.iter().filter(|source| source.is_same(face)).count() != 1)
    {
        return Err(history_failure(
            "expected history to cover each result face exactly once",
        ));
    }
    Ok(())
}

fn surface_trims(shell: &Shape, original: [&Shape; 2]) -> Result<[Shape; 2], EvaluationFailure> {
    let edges = Explorer::new(shell, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| native(Phase::History, "shell edges", cause))?
        .collect::<Vec<_>>();
    let [first, last] = original.map(Shape::clone);
    if first.is_same(&last)
        || [&first, &last]
            .into_iter()
            .any(|source| edges.iter().filter(|edge| source.is_same(edge)).count() != 1)
    {
        return Err(history_failure(
            "expected two distinct source edges on the shell boundary",
        ));
    }
    Ok([first, last])
}

fn circle(section: &ResolvedLoftCircle) -> Result<Edge, EvaluationFailure> {
    native_circle(
        section.center,
        section.normal,
        section.x_direction,
        section.radius,
    )
    .map_err(|cause| {
        Phase::Profile.native(
            Entity::SketchEntity(section.source.circle.0),
            "loft section circle".into(),
            cause,
        )
    })
}

fn native_circle(
    [x, y, z]: [f64; 3],
    [nx, ny, nz]: [f64; 3],
    [xx, xy, xz]: [f64; 3],
    radius: f64,
) -> Result<Edge, Failure> {
    let frame = Axis2::with_x_direction(
        Point3::new(x, y, z),
        Direction3::new(nx, ny, nz)?,
        Direction3::new(xx, xy, xz)?,
    )?;
    BRepBuilderAPIMakeEdge::from_circ(Circle3::new(frame, radius)?)?.edge()
}

fn wall(maker: &mut BRepOffsetAPIThruSections, section: &Edge) -> Result<Shape, EvaluationFailure> {
    let generated = maker
        .generated(section.as_ref())
        .map_err(|cause| native(Phase::History, "generated wall", cause))?;
    generated
        .first()
        .filter(|_| generated.len() == 1)
        .cloned()
        .ok_or_else(|| history_failure("expected one generated face per circular section"))
}

fn history_failure(context: &str) -> EvaluationFailure {
    Phase::History.refused(
        Kind::IncompleteHistory,
        Entity::Body,
        format!("loft: {context}"),
    )
}

fn native(phase: Phase, context: &str, cause: Failure) -> EvaluationFailure {
    phase.native(Entity::Body, format!("loft: {context}"), cause)
}

#[cfg(test)]
#[path = "loft_tests.rs"]
mod tests;
