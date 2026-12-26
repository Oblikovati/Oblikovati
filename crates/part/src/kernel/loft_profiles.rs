// SPDX-License-Identifier: GPL-2.0-only
//! Build a Loft through two or more closed profiles of any curves (#4425).
//!
//! The native builder makes the solid. A surface loft is the wall of the same solid, so both
//! results have the same faces, edges, and names.
use super::*;
use crate::{
    feature::sketch_loft::{ResolvedLoftProfile, ResolvedProfileLoft},
    kernel::{
        sketch_prism::profile_extent::resolved_profile_extent,
        sweep::path::{NativePath, build_path},
    },
};
use martensite_tkbrep::topods::{Builder, Shell};

/// The checked body, and the source curves of each face of its wall.
pub(crate) struct ProfileLoftCandidate {
    pub(crate) shape: Shape,
    /// The solid that has the wall and both caps. It names the edges of a surface too.
    pub(crate) solid: Shape,
    pub(crate) caps: [(u64, Shape); 2],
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

/// The solid through the sections, with the first and the last cap.
struct SolidLoft {
    solid: Shape,
    caps: [Shape; 2],
    wall: Vec<(Vec<u64>, Shape)>,
}

/// Build the body of a loft through closed profiles.
pub(crate) fn build_profile_loft(
    input: &ResolvedProfileLoft<'_>,
    policy: PrismResolutionPolicy,
) -> Result<ProfileLoftCandidate, EvaluationFailure> {
    let resolution = policy.for_size(size(&input.sections)?).map_err(|cause| {
        let text = format!("loft resolution: {cause}");
        Phase::Input.refused(Kind::InvalidInput, Entity::Body, text)
    })?;
    let limit = resolution.maximum_tolerance;
    let sections = input.sections.iter().map(native_section);
    let sections = sections.collect::<Result<Vec<_>, _>>()?;
    let SolidLoft { solid, caps, wall } = solid_loft(&sections, limit)?;
    let shape = result_shape(&solid, &wall, input.output)?;
    let achieved = crate::kernel::checked_shape::measured_tolerances(&shape, limit, "loft")?;
    let [start, end] = caps;
    let last = sections.len() - 1;
    Ok(ProfileLoftCandidate {
        shape,
        solid,
        caps: [(sections[0].sketch, start), (sections[last].sketch, end)],
        wall,
        output: input.output,
        resolution,
        achieved,
    })
}

/// Build the checked solid, and find the sources of its faces.
fn solid_loft(sections: &[NativeSection], tolerance: f64) -> Result<SolidLoft, EvaluationFailure> {
    let mut maker = BRepOffsetAPIThruSections::new(true, false, tolerance);
    for section in sections {
        maker.add_wire(&section.path.wire);
    }
    let solid = maker.shape().cloned();
    let solid = solid.map_err(|cause| native(Phase::Loft, "body through the profiles", cause))?;
    require_body_kind(&solid, true)?;
    crate::kernel::checked_shape::require_geometry(&solid, "loft result")?;
    let caps = [maker.first_shape(), maker.last_shape()].map(|face| face.as_ref().clone());
    let wall = wall_history(&mut maker, sections)?;
    verify_faces(&solid, &sources(&caps, &wall))?;
    Ok(SolidLoft { solid, caps, wall })
}

fn sources<'a>(caps: &'a [Shape; 2], wall: &'a [(Vec<u64>, Shape)]) -> Vec<&'a Shape> {
    caps.iter()
        .chain(wall.iter().map(|(_, face)| face))
        .collect()
}

/// The largest profile and the largest distance between two profiles give the size of the model.
fn size(sections: &[ResolvedLoftProfile<'_>]) -> Result<f64, EvaluationFailure> {
    let mut size = 0.0_f64;
    let mut centers: Vec<[f64; 3]> = Vec::with_capacity(sections.len());
    for section in sections {
        let extent = resolved_profile_extent(&section.sketch)?;
        let center = [0, 1].map(|axis| f64::midpoint(extent.minimum[axis], extent.maximum[axis]));
        let center = section.sketch.plane.to_model(center).map_err(|cause| {
            Phase::Placement.refused(Kind::InvalidInput, Entity::Body, cause.to_string())
        })?;
        let apart = centers.iter().map(|other| distance(*other, center));
        size = apart.fold(size.max(extent.diagonal), f64::max);
        centers.push(center);
    }
    Ok(size)
}

fn distance(left: [f64; 3], right: [f64; 3]) -> f64 {
    let parts = left.into_iter().zip(right).map(|(a, b)| a - b);
    parts.fold(0.0, f64::hypot)
}

fn native_section(section: &ResolvedLoftProfile<'_>) -> Result<NativeSection, EvaluationFailure> {
    let sketch = section.sketch.sketch.id();
    let source = crate::history::ResolvedDocumentSketch {
        sketch: section.sketch.sketch,
        plane: section.sketch.plane,
        verification: section.sketch.verification,
    };
    let path = build_path(source, &section.boundary)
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

/// Each face comes from one curve or more of each section. These curves are its identity.
fn wall_history(
    maker: &mut BRepOffsetAPIThruSections,
    sections: &[NativeSection],
) -> Result<Vec<(Vec<u64>, Shape)>, EvaluationFailure> {
    let mut wall: Vec<(Vec<u64>, Shape)> = Vec::new();
    for section in sections {
        for (curve, edge) in &section.path.edges {
            let faces = maker
                .generated(edge.as_ref())
                .map_err(|cause| native(Phase::History, "generated wall", cause))?;
            if faces.is_empty() {
                let text = format!("loft section curve {curve:?}: expected a generated face");
                let entity = Entity::SketchEntity(curve.0);
                return Err(Phase::History.refused(Kind::IncompleteHistory, entity, text));
            }
            for face in faces.iter() {
                add_source(&mut wall, face, [section.sketch, curve.0]);
            }
        }
    }
    Ok(wall)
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
    require_body_kind(&shape, false)?;
    crate::kernel::checked_shape::require_geometry(&shape, "loft surface")?;
    Ok(shape)
}
