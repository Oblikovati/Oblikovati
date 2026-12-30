// SPDX-License-Identifier: GPL-2.0-only
//! Extrude the boundary of a profile, or a chain of open curves, to a surface without caps (#4432).
use crate::{
    feature::sketch_prism::{ResolvedSketchPrism, SketchDirectedCurve},
    history::ResolvedDocumentSketch,
    kernel::{
        EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
        EvaluationPhase as Phase, PrismAchievedTolerance, PrismResolution, PrismResolutionPolicy,
        checked_shape,
        prism::placement::model_displacement,
        sketch_prism::{discover_open_sketch_chains, regions::resolved_region_list},
        sweep::path::build_path,
    },
};
use martensite_tkbo::profile_extrusion::PlanarRegion;
use martensite_tkbrep::{
    brep_tools::outer_wire,
    topexp,
    topods::{Edge, Shape, Wire},
};
use martensite_tkernel::standard::Failure;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

const SUBJECT: &str = "surface extrusion";

/// A shape and the source numbers that give it its name.
pub(crate) type SourcedShape = (Vec<u64>, Shape);

/// The swept shell. Each part of it knows the sketch curves that made it.
pub(crate) struct ProfileSheet {
    pub(crate) shell: Shape,
    /// One face for each curve.
    pub(crate) faces: Vec<SourcedShape>,
    /// The curves at the start and at the end of the sweep.
    pub(crate) trims: [Vec<SourcedShape>; 2],
    /// The edges along the sweep, with each curve that ends there and the end (1 or 2) of it.
    pub(crate) sides: Vec<SourcedShape>,
    pub(crate) resolution: PrismResolution,
    pub(crate) achieved: PrismAchievedTolerance,
}

/// The number of a sketch curve and its edge in the model.
type CurveEdge = (u64, Edge);

struct SheetSource {
    wire: Wire,
    edges: Vec<CurveEdge>,
}

/// Sweep the profile of `input` along its displacement.
pub(crate) fn build_profile_sheet(
    input: &ResolvedSketchPrism<'_>,
    policy: PrismResolutionPolicy,
) -> Result<ProfileSheet, EvaluationFailure> {
    require_sheet_inputs(input)?;
    let resolution = policy.for_sketch(&input.sketch)?;
    let source = sheet_source(input, resolution)?;
    let vector = model_displacement(input.sweep_start, input.displacement)?;
    let maker = BRepPrimAPIMakePrism::new(source.wire.as_ref(), vector, true, true);
    let maker = maker.map_err(|cause| native("expected a swept wire", cause))?;
    checked_sheet(maker, &source, resolution)
}

fn checked_sheet(
    mut maker: BRepPrimAPIMakePrism,
    source: &SheetSource,
    resolution: PrismResolution,
) -> Result<ProfileSheet, EvaluationFailure> {
    let shell = maker.shape().cloned();
    let shell = shell.map_err(|cause| native("expected a completed shell", cause))?;
    checked_shape::require_geometry(&shell, SUBJECT)?;
    let achieved =
        checked_shape::measured_tolerances(&shell, resolution.maximum_tolerance, SUBJECT)?;
    Ok(ProfileSheet {
        faces: side_faces(&mut maker, &source.edges)?,
        trims: trim_edges(&mut maker, &source.edges)?,
        sides: side_edges(&mut maker, &source.edges)?,
        shell,
        resolution,
        achieved,
    })
}

fn require_sheet_inputs(input: &ResolvedSketchPrism<'_>) -> Result<(), EvaluationFailure> {
    let taper = [input.taper_radians, input.second_taper_radians];
    if input.neutral.is_some() || taper != [0.0; 2] {
        return Err(refused(format!(
            "taper {taper:?} rad: expected no taper for a surface"
        )));
    }
    if !input.selection.holes.is_empty() || !input.additional_outputs.is_empty() {
        let (holes, others) = (input.selection.holes.len(), input.additional_outputs.len());
        return Err(refused(format!(
            "{holes} inner loops and {others} more profiles: expected one boundary"
        )));
    }
    Ok(())
}

fn numbered<Id>(edges: &[(Id, Edge)], number: impl Fn(&Id) -> u64) -> Vec<CurveEdge> {
    let edges = edges.iter();
    edges.map(|(id, edge)| (number(id), edge.clone())).collect()
}

/// The outer wire of the closed profile, or the wire of the open chain.
fn sheet_source(
    input: &ResolvedSketchPrism<'_>,
    resolution: PrismResolution,
) -> Result<SheetSource, EvaluationFailure> {
    let placed = || ResolvedDocumentSketch {
        plane: input.sweep_start,
        ..input.sketch
    };
    if is_open(input) {
        return open_source(placed(), &input.selection.outer);
    }
    let regions = resolved_region_list(placed(), PrismResolutionPolicy::Fixed(resolution))?;
    let list = regions.as_deref();
    let found = list.and_then(|list| list.resolve_by_boundary(input.selection).ok());
    let (_, region) = found.ok_or_else(|| missing_profile(input))?;
    closed_source(region)
}

fn missing_profile(input: &ResolvedSketchPrism<'_>) -> EvaluationFailure {
    let selection = input.selection;
    refused(format!(
        "profile {selection:?}: expected a current profile or an open chain of curves"
    ))
}

/// Whether the sketch now has the first selected curve in a chain with two free ends.
fn is_open(input: &ResolvedSketchPrism<'_>) -> bool {
    let first = input.selection.outer.first().map(|member| member.curve);
    let chains = discover_open_sketch_chains(input.sketch.sketch.geometry(), None);
    let mut members = chains.iter().flat_map(|chain| &chain.outer);
    members.any(|member| Some(member.curve) == first)
}

fn closed_source(region: &PlanarRegion) -> Result<SheetSource, EvaluationFailure> {
    let wire = outer_wire(region.face());
    Ok(SheetSource {
        wire: wire.map_err(|cause| native("expected the boundary of the profile", cause))?,
        edges: numbered(region.edges(), |id| id.0),
    })
}

fn open_source(
    sketch: ResolvedDocumentSketch<'_>,
    chain: &[SketchDirectedCurve],
) -> Result<SheetSource, EvaluationFailure> {
    let path = build_path(sketch, chain)?;
    Ok(SheetSource {
        edges: numbered(&path.edges, |id| id.0),
        wire: path.wire,
    })
}

fn side_faces(
    maker: &mut BRepPrimAPIMakePrism,
    edges: &[CurveEdge],
) -> Result<Vec<SourcedShape>, EvaluationFailure> {
    let face = |(curve, edge): &CurveEdge| Ok((vec![*curve], one_generated(maker, edge.as_ref())?));
    edges.iter().map(face).collect()
}

fn trim_edges(
    maker: &mut BRepPrimAPIMakePrism,
    edges: &[CurveEdge],
) -> Result<[Vec<SourcedShape>; 2], EvaluationFailure> {
    let mut trims = [Vec::new(), Vec::new()];
    for (curve, edge) in edges {
        let ends = [
            maker.first_shape_of(edge.as_ref()),
            maker.last_shape_of(edge.as_ref()),
        ];
        for (trim, end) in trims.iter_mut().zip(ends) {
            let end = end.map_err(|cause| native("expected the ends of a side face", cause))?;
            trim.push((vec![*curve], end));
        }
    }
    Ok(trims)
}

/// A vertex of the profile, with each curve that ends there and the end (1 or 2) of that curve.
type Corner = (Vec<[u64; 2]>, Shape);

fn corners(edges: &[CurveEdge]) -> Vec<Corner> {
    let mut corners: Vec<Corner> = Vec::new();
    for (curve, edge) in edges {
        let (first, last) = topexp::vertices(edge, false);
        for (end, vertex) in [(1, first), (2, last)] {
            let vertex: &Shape = vertex.as_ref();
            match corners.iter_mut().find(|(_, own)| own.is_same(vertex)) {
                Some((sources, _)) => sources.push([*curve, end]),
                None => corners.push((vec![[*curve, end]], vertex.clone())),
            }
        }
    }
    corners
}

/// Each corner of the profile makes one edge. Its curves and their ends give a name that is
/// unique also for the two sides of one line.
fn side_edges(
    maker: &mut BRepPrimAPIMakePrism,
    edges: &[CurveEdge],
) -> Result<Vec<SourcedShape>, EvaluationFailure> {
    let side = |(mut sources, vertex): Corner| {
        sources.sort_unstable();
        Ok((sources.concat(), one_generated(maker, &vertex)?))
    };
    corners(edges).into_iter().map(side).collect()
}

fn one_generated(
    maker: &mut BRepPrimAPIMakePrism,
    source: &Shape,
) -> Result<Shape, EvaluationFailure> {
    let made = maker.generated(source);
    let made = made.map_err(|cause| native("expected the history of the sweep", cause))?;
    let count = made.len();
    let first = made.first().filter(|_| count == 1).cloned();
    first.ok_or_else(|| {
        let message = format!("{SUBJECT} history: got {count} shapes, expected one");
        Phase::History.refused(Kind::IncompleteHistory, Entity::Body, message)
    })
}

fn refused(message: String) -> EvaluationFailure {
    let message = format!("{SUBJECT} {message}");
    Phase::Input.refused(Kind::InvalidInput, Entity::Body, message)
}

fn native(expected: &str, cause: Failure) -> EvaluationFailure {
    Phase::Prism.native(Entity::Body, format!("{SUBJECT}: {expected}"), cause)
}
