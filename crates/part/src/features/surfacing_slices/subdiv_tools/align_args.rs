// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of the subdivision tools that align a body to other geometry (#4405).
use super::{
    super::source_args::SourceArgs,
    panel::{ALIGNED_PARTS, CURVE_PROJECTIONS, DISTRIBUTIONS, SURFACE_PROJECTIONS},
    tool_args::list,
    wire_add::keys as k,
};
use crate::{
    feature::surfacing_feature::CageTool,
    features::spec::prelude::*,
    surfacing::subd::{
        AlignedPart, CurveAlignment, CurveDistribution, CurveProjection, SurfaceAlignment,
        SurfaceContact, SurfaceProjection,
    },
};

/// The largest distance (cm) from the symmetry plane of a vertex that goes on it.
const DEFAULT_TOLERANCE: f64 = 0.1;

pub(super) fn align_tool(
    (doc, source): (&PartDocument, SourceArgs<'_>),
    name: &str,
) -> Result<CageTool, DomainError> {
    if name == "symmetryAlign" {
        let tolerance_cm = source.length_or(doc, k::TOLERANCE, DEFAULT_TOLERANCE)?;
        return Ok(CageTool::SymmetryAlign { tolerance_cm });
    }
    let vertices = list(source, k::PICKS)?;
    Ok(match name {
        "alignToCurve" => CageTool::AlignToCurve {
            alignment: curve_alignment(source)?,
            vertices,
        },
        _ => CageTool::AlignToSurface {
            alignment: surface_alignment(source)?,
            vertices,
        },
    })
}

fn aligned_part(source: SourceArgs<'_>) -> Result<AlignedPart, DomainError> {
    Ok(match source.choice_or_first(k::ALIGN, ALIGNED_PARTS)? {
        "limitSurface" => AlignedPart::LimitSurface,
        _ => AlignedPart::ControlCage,
    })
}

fn curve_alignment(source: SourceArgs<'_>) -> Result<CurveAlignment, DomainError> {
    // A curve gives no tangent plane, thus the rows beside the border do not move.
    if degree(source)? != 3 {
        return Err(unsupported_degree(source, "3 for a curve"));
    }
    let projection = curve_projection(source)?;
    let start = source.number(k::RANGE[0], 0.0)?;
    Ok(CurveAlignment {
        part: aligned_part(source)?,
        projection,
        distribution: distribution(source, projection)?,
        range: [start, source.number(k::RANGE[1], 1.0)?],
    })
}

fn distribution(
    source: SourceArgs<'_>,
    projection: CurveProjection,
) -> Result<CurveDistribution, DomainError> {
    let name = source.choice_or_first(k::DISTRIBUTION, DISTRIBUTIONS)?;
    match (name, projection) {
        ("arcLength", CurveProjection::Closest) => Err(wire_err(
            format!("{} {name:?}", source.label(k::DISTRIBUTION)),
            "the projection \"normal\" or \"view\": with \"closest\" each vertex has its own point",
        )),
        ("arcLength", _) => Ok(CurveDistribution::ArcLength),
        _ => Ok(CurveDistribution::Parameter),
    }
}

fn curve_projection(source: SourceArgs<'_>) -> Result<CurveProjection, DomainError> {
    let name = source.choice_or_first(k::PROJECTION, CURVE_PROJECTIONS)?;
    let direction = source.vector(k::DIRECTION)?;
    match (name, direction) {
        ("closest", None) => Ok(CurveProjection::Closest),
        ("normal", None) => Ok(CurveProjection::Normal),
        ("view", Some(direction)) => Ok(CurveProjection::Along(direction)),
        _ => Err(wire_err(
            format!(
                "{} {direction:?} with the projection {name:?}",
                source.label(k::DIRECTION)
            ),
            "a direction for the projection \"view\", and none for the others",
        )),
    }
}

fn surface_alignment(source: SourceArgs<'_>) -> Result<SurfaceAlignment, DomainError> {
    let contact = match degree(source)? {
        2 => SurfaceContact::Tangent,
        3 => SurfaceContact::Curvature,
        _ => return Err(unsupported_degree(source, "2 or 3 for a surface")),
    };
    let projection = match source.choice_or_first(k::PROJECTION, SURFACE_PROJECTIONS)? {
        "x" => SurfaceProjection::X,
        "y" => SurfaceProjection::Y,
        "z" => SurfaceProjection::Z,
        _ => SurfaceProjection::Closest,
    };
    Ok(SurfaceAlignment {
        part: aligned_part(source)?,
        projection,
        contact,
    })
}

fn degree(source: SourceArgs<'_>) -> Result<usize, DomainError> {
    source.count(k::APPROXIMATION, 3)
}

fn unsupported_degree(source: SourceArgs<'_>, expected: &str) -> DomainError {
    let given = &source.args[k::APPROXIMATION];
    wire_err(
        format!("{} {given}", source.label(k::APPROXIMATION)),
        format!("the degree {expected}"),
    )
}
