// SPDX-License-Identifier: GPL-2.0-only
//! Build a Loft through two or more closed profiles of any curves (#4425).
//!
//! The native builder makes the solid. A surface loft is the wall of the same solid, so both
//! results have the same faces, edges, and names.
use super::*;
use crate::{
    feature::{
        sketch_loft::{
            LoftProfileSource, ResolvedLoftProfile, ResolvedLoftRail, ResolvedProfileLoft,
        },
        sketch_prism::SketchDirectedCurve,
    },
    kernel::{
        sketch_prism::profile_extent::resolved_profile_extent,
        sweep::{
            build_spatial_spine,
            path::{NativePath, build_path},
        },
    },
    tolerances::DIRECTION_TOL,
};
use martensite_tkbrep::topods::{Builder, Shell};
use martensite_tkoffset::guided_loft::{
    GuidedLoftOptions, LoftGuideRail, LoftSectionStation, build_guided_loft,
};

#[path = "loft_guided_faces.rs"]
mod guided_faces;
use guided_faces::{guided_wall_lineage, split_guided_faces};

/// The checked body, and the source curves of each face of its wall.
pub(crate) struct ProfileLoftCandidate {
    pub(crate) shape: Shape,
    /// The solid that has the wall and both caps. It names the edges of a surface too.
    pub(crate) solid: Shape,
    /// The first and the last cap, or none for a closed loop.
    pub(crate) caps: Vec<(u64, Shape)>,
    /// The sketches of the first and the last section.
    pub(crate) ends: [u64; 2],
    /// Each wall face with a sketch and a curve of each section that made it.
    pub(crate) wall: Vec<(Vec<u64>, Shape)>,
    pub(crate) output: SketchLoftOutput,
    pub(crate) resolution: PrismResolution,
    pub(crate) achieved: PrismAchievedTolerance,
}

struct NativeSection {
    sketch: u64,
    path: NativePath,
}

/// The solid through the sections, with the first and the last cap. A closed loop has no cap.
struct SolidLoft {
    solid: Shape,
    caps: Vec<Shape>,
    wall: Vec<(Vec<u64>, Shape)>,
}

/// Build the body of a loft through closed profiles.
pub(crate) fn build_profile_loft(
    input: &ResolvedProfileLoft<'_>,
    policy: PrismResolutionPolicy,
) -> Result<ProfileLoftCandidate, EvaluationFailure> {
    let resolution = loft_resolution(input, policy)?;
    let sections = native_sections(&input.sections)?;
    let loft = build_loft_solid(&sections, input, resolution.maximum_tolerance)?;
    finalize_profile_loft(&sections, loft, input.output, resolution)
}

fn finalize_profile_loft(
    sections: &[NativeSection],
    loft: SolidLoft,
    output: SketchLoftOutput,
    resolution: PrismResolution,
) -> Result<ProfileLoftCandidate, EvaluationFailure> {
    let shape = result_shape(&loft.solid, &loft.wall, output)?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(
        &shape,
        resolution.maximum_tolerance,
        "loft",
    )?;
    Ok(build_profile_candidate(
        sections, loft, shape, output, resolution, achieved,
    ))
}

fn build_profile_candidate(
    sections: &[NativeSection],
    loft: SolidLoft,
    shape: Shape,
    output: SketchLoftOutput,
    resolution: PrismResolution,
    achieved: PrismAchievedTolerance,
) -> ProfileLoftCandidate {
    let ends = [0, sections.len() - 1].map(|index| sections[index].sketch);
    ProfileLoftCandidate {
        shape,
        solid: loft.solid,
        caps: ends.into_iter().zip(loft.caps).collect(),
        ends,
        wall: loft.wall,
        output,
        resolution,
        achieved,
    }
}

fn native_sections(
    sections: &[ResolvedLoftProfile<'_>],
) -> Result<Vec<NativeSection>, EvaluationFailure> {
    sections.iter().map(native_section).collect()
}

fn loft_resolution(
    input: &ResolvedProfileLoft<'_>,
    policy: PrismResolutionPolicy,
) -> Result<PrismResolution, EvaluationFailure> {
    policy.for_size(size(&input.sections)?).map_err(|cause| {
        Phase::Input.refused(
            Kind::InvalidInput,
            Entity::Body,
            format!("loft resolution: {cause}"),
        )
    })
}

fn build_loft_solid(
    sections: &[NativeSection],
    input: &ResolvedProfileLoft<'_>,
    limit: f64,
) -> Result<SolidLoft, EvaluationFailure> {
    if input.closed {
        require_ring(&input.sections)?;
    }
    if input.rails.is_empty() {
        solid_loft(sections, input.closed, limit)
    } else {
        guided_solid_loft(sections, &input.sections, &input.rails, limit)
    }
}

/// Between parallel sections a closed loop goes back through its own material.
fn require_ring(sections: &[ResolvedLoftProfile<'_>]) -> Result<(), EvaluationFailure> {
    let normals: Vec<_> = sections.iter().map(|s| s.plane().normal()).collect();
    let turn = |normal: &[f64; 3]| {
        let [a, b] = [normals[0], *normal];
        (0..3)
            .map(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
            .fold(0.0, f64::hypot)
    };
    if normals.iter().any(|normal| turn(normal) > DIRECTION_TOL) {
        return Ok(());
    }
    let text = "Closed Loop through parallel sections: expected sections around an axis";
    Err(Phase::Profile.refused(Kind::InvalidInput, Entity::Body, text.into()))
}

/// Build the checked solid, and find the sources of its faces.
fn solid_loft(
    sections: &[NativeSection],
    closed: bool,
    tolerance: f64,
) -> Result<SolidLoft, EvaluationFailure> {
    let mut maker = BRepOffsetAPIThruSections::new(true, false, tolerance);
    // The builder closes the wall when the last wire is the first one.
    for section in sections.iter().chain(sections.first().filter(|_| closed)) {
        maker.add_wire(&section.path.wire);
    }
    let solid = maker.shape().cloned();
    let solid = solid.map_err(|cause| native(Phase::Loft, "body through the profiles", cause))?;
    require_body_kind(&solid, true)?;
    crate::kernel::checked_shape::require_geometry(&solid, "loft result")?;
    let caps = end_caps(&maker, closed);
    let wall = wall_history(&mut maker, sections)?;
    verify_faces(&solid, &sources(&caps, &wall))?;
    Ok(SolidLoft { solid, caps, wall })
}

/// A closed loop has no caps.
fn end_caps(maker: &BRepOffsetAPIThruSections, closed: bool) -> Vec<Shape> {
    if closed {
        return Vec::new();
    }
    let caps = [maker.first_shape(), maker.last_shape()];
    caps.map(|face| face.as_ref().clone()).into()
}

fn guided_solid_loft(
    sections: &[NativeSection],
    profiles: &[ResolvedLoftProfile<'_>],
    rails: &[ResolvedLoftRail<'_>],
    tolerance: f64,
) -> Result<SolidLoft, EvaluationFailure> {
    let solid = build_guided_solid(sections, rails, tolerance)?;
    require_body_kind(&solid, true)?;
    crate::kernel::checked_shape::require_geometry(&solid, "guided loft result")?;
    let planes = [profiles[0].plane(), profiles[profiles.len() - 1].plane()];
    let (caps, wall_faces) = split_guided_faces(&solid, planes, tolerance.max(1e-3))?;
    let wall = guided_wall_lineage(&wall_faces, &caps, sections, tolerance.max(1e-2))?;
    verify_faces(&solid, &sources(&caps, &wall))?;
    let caps = caps.into();
    Ok(SolidLoft { solid, caps, wall })
}

fn build_guided_solid(
    sections: &[NativeSection],
    rails: &[ResolvedLoftRail<'_>],
    tolerance: f64,
) -> Result<Shape, EvaluationFailure> {
    let stations = guided_stations(sections);
    let native_rails = rails
        .iter()
        .enumerate()
        .map(|(i, r)| native_rail(i, r))
        .collect::<Result<Vec<_>, _>>()?;
    let options = GuidedLoftOptions::new(tolerance, tolerance.max(1.0e-2));
    let built = build_guided_loft(&stations, &native_rails, &options)
        .map_err(|cause| native(Phase::Loft, "guided loft through rails", cause))?
        .map_err(|decline| {
            let text = format!("guided loft declined: {decline:?}");
            Phase::Loft.refused(Kind::InvalidInput, Entity::Body, text)
        })?;
    Ok(built.solid().clone().into_shape())
}

fn guided_stations(sections: &[NativeSection]) -> Vec<LoftSectionStation> {
    sections
        .iter()
        .enumerate()
        .map(|(i, s)| LoftSectionStation::new(format!("s{i}"), s.path.wire.clone()))
        .collect()
}

fn native_rail(
    index: usize,
    rail: &ResolvedLoftRail<'_>,
) -> Result<LoftGuideRail, EvaluationFailure> {
    let sketch = rail.sketch.sketch.id();
    let member = [SketchDirectedCurve {
        curve: rail.curve,
        reversed: false,
    }];
    let path = build_path(rail_source(rail), &member)
        .map_err(|cause| cause.for_sketch(sketch, format!("loft rail {sketch:?}")))?;
    let [(_, edge)] = path.edges.as_slice() else {
        let text = format!("loft rail {sketch:?}: expected a single guide curve");
        return Err(Phase::Profile.refused(Kind::InvalidInput, Entity::Body, text));
    };
    Ok(LoftGuideRail::new(format!("r{index}"), edge.clone()))
}

fn rail_source<'a>(rail: &ResolvedLoftRail<'a>) -> crate::history::ResolvedDocumentSketch<'a> {
    crate::history::ResolvedDocumentSketch {
        sketch: rail.sketch.sketch,
        plane: rail.sketch.plane,
        verification: rail.sketch.verification,
    }
}

fn sources<'a>(caps: &'a [Shape], wall: &'a [(Vec<u64>, Shape)]) -> Vec<&'a Shape> {
    caps.iter()
        .chain(wall.iter().map(|(_, face)| face))
        .collect()
}

/// The largest profile and the largest distance between two profiles give the size of the model.
fn size(sections: &[ResolvedLoftProfile<'_>]) -> Result<f64, EvaluationFailure> {
    let mut size = 0.0_f64;
    let mut centers: Vec<[f64; 3]> = Vec::with_capacity(sections.len());
    for section in sections {
        let (center, diagonal) = center_and_diagonal(section)?;
        let apart = centers.iter().map(|other| distance(*other, center));
        size = apart.fold(size.max(diagonal), f64::max);
        centers.push(center);
    }
    Ok(size)
}

fn center_and_diagonal(
    section: &ResolvedLoftProfile<'_>,
) -> Result<([f64; 3], f64), EvaluationFailure> {
    let source = match &section.source {
        LoftProfileSource::Spatial(found) => return Ok((found.center, found.diagonal)),
        LoftProfileSource::Planar(source) => source,
    };
    let extent = resolved_profile_extent(source)?;
    let center = [0, 1].map(|axis| f64::midpoint(extent.minimum[axis], extent.maximum[axis]));
    let center = source.plane.to_model(center).map_err(|cause| {
        Phase::Placement.refused(Kind::InvalidInput, Entity::Body, cause.to_string())
    })?;
    Ok((center, extent.diagonal))
}

fn distance(left: [f64; 3], right: [f64; 3]) -> f64 {
    let parts = left.into_iter().zip(right).map(|(a, b)| a - b);
    parts.fold(0.0, f64::hypot)
}

fn native_section(section: &ResolvedLoftProfile<'_>) -> Result<NativeSection, EvaluationFailure> {
    let sketch = section.sketch();
    let path = section_path(section)
        .map_err(|cause| cause.for_sketch(sketch, format!("loft section {sketch:?}")))?;
    let closed = BRepTool::is_closed(path.wire.as_ref())
        .map_err(|cause| native(Phase::Profile, "section closure", cause))?;
    if !closed {
        let text = format!("loft section {sketch:?}: expected a closed profile");
        return Err(Phase::Profile.refused(Kind::InvalidInput, Entity::Body, text));
    }
    Ok(NativeSection {
        sketch: sketch.0,
        path,
    })
}

fn section_path(section: &ResolvedLoftProfile<'_>) -> Result<NativePath, EvaluationFailure> {
    let source = match &section.source {
        LoftProfileSource::Spatial(found) => {
            return build_spatial_spine(found.sketch, &section.boundary);
        }
        LoftProfileSource::Planar(source) => source,
    };
    let source = crate::history::ResolvedDocumentSketch {
        sketch: source.sketch,
        plane: source.plane,
        verification: source.verification,
    };
    build_path(source, &section.boundary)
}

/// Each face comes from one curve or more of each section. These curves are its identity.
fn wall_history(
    maker: &mut BRepOffsetAPIThruSections,
    sections: &[NativeSection],
) -> Result<Vec<(Vec<u64>, Shape)>, EvaluationFailure> {
    let mut wall: Vec<(Vec<u64>, Shape)> = Vec::new();
    for section in sections {
        for (curve, edge) in &section.path.edges {
            record_section_wall_faces(maker, section.sketch, *curve, edge.as_ref(), &mut wall)?;
        }
    }
    Ok(wall)
}

fn record_section_wall_faces(
    maker: &mut BRepOffsetAPIThruSections,
    sketch: u64,
    curve: crate::sketch::SketchEntityId,
    edge: &Shape,
    wall: &mut Vec<(Vec<u64>, Shape)>,
) -> Result<(), EvaluationFailure> {
    let faces = maker
        .generated(edge)
        .map_err(|cause| native(Phase::History, "generated wall", cause))?;
    if faces.is_empty() {
        return Err(missing_wall_face_error(curve));
    }
    for face in faces.iter() {
        add_source(wall, face, [sketch, curve.0]);
    }
    Ok(())
}

fn missing_wall_face_error(curve: crate::sketch::SketchEntityId) -> EvaluationFailure {
    let text = format!("loft section curve {curve:?}: expected a generated face");
    Phase::History.refused(Kind::IncompleteHistory, Entity::SketchEntity(curve.0), text)
}

fn add_source(wall: &mut Vec<(Vec<u64>, Shape)>, face: &Shape, source: [u64; 2]) {
    match wall.iter_mut().find(|(_, known)| known.is_same(face)) {
        Some((sources, _)) => sources.extend(source),
        None => wall.push((source.to_vec(), face.clone())),
    }
}

fn result_shape(
    solid: &Shape,
    wall: &[(Vec<u64>, Shape)],
    output: SketchLoftOutput,
) -> Result<Shape, EvaluationFailure> {
    if output == SketchLoftOutput::Solid {
        return Ok(solid.clone());
    }
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    for (_, face) in wall {
        Builder
            .add(&mut shape, face)
            .map_err(|cause| native(Phase::Loft, "shell of the wall", cause))?;
    }
    crate::kernel::checked_shape::require_geometry(&shape, "loft surface")?;
    Ok(shape)
}

#[cfg(test)]
#[path = "loft_profiles_tests.rs"]
mod tests;
