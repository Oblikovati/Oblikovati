// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Symmetry Plane Align.
use super::{
    super::source_args::SourceArgs, CONTINUITY, EDGE, EDGES, PLANE, PROJECT, SCALE, TARGET,
};
use crate::{
    feature::surfacing_feature::{
        SurfacingGeometryRef, SurfacingOperation, resolve_work_plane_ref,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_plane_ref::resolve_origin_or_work_plane,
        wire_surfacing_fillets::resolve_set_surface,
        wire_surfacing_refs::{
            eval_scalar_expr_or, finalize_with_refs, parse_continuity_str, single_body_refs,
        },
        wire_surfacing_trim::plane_reference,
    },
    surfacing::{
        ContinuityOrder,
        align_rebuild::SymmetryAlign,
        primary_surfaces::NurbsSurfacePatch,
        symmetry::{SurfaceBoundaryEdge, SymmetryPlane},
    },
};
use oblikovati_api::wire::featureargs::{KIND_SYMMETRY_PLANE_ALIGN, SymmetryPlaneAlign};
use serde_json::Value;

const SIDES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::UMin,
    SurfaceBoundaryEdge::UMax,
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::VMax,
];

pub(crate) const SYMMETRY_ALIGN_ARGS: ArgTable = ArgTable {
    object: &[TARGET],
    text: &["curveEnd", PLANE, SCALE],
    boolean: &[PROJECT],
    choice: &[
        (EDGE, &[EDGES[0].1, EDGES[1].1, EDGES[2].1, EDGES[3].1]),
        (CONTINUITY, &["g0", "g1", "g2", "g3"]),
    ],
    // The target is a surface. There is no function for a curve yet.
    limited: &[("curveEnd", &[])],
    ..NO_ARGS
};

/// Align one side of a surface of the part to its image, in the place of the surface.
pub(crate) fn add_symmetry_align(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_SYMMETRY_PLANE_ALIGN;
    let request: SymmetryPlaneAlign =
        serde_json::from_value(args.clone()).map_err(|cause| wire_err(kind, cause))?;
    let source = SourceArgs { args, kind };
    let plane = plane_of(doc, source)?;
    let align = read_align(doc, source, &request, &plane)?;
    let target = [request.target];
    let target = resolve_set_surface(doc, eval, Some(&target), &source.label(TARGET))?;
    let mut refs = single_body_refs(target.geom_ref);
    refs.face_refs.push(plane);
    let op = aligned(target.patch, align);
    let (_, made) = finalize_with_refs(doc, kind, op, refs)?;
    Ok(("SymmetryPlaneAlign".into(), made))
}

const fn aligned(base_surface: NurbsSurfacePatch, align: SymmetryAlign) -> SurfacingOperation {
    SurfacingOperation::SymmetryPlaneAlign {
        base_surface,
        align,
    }
}

/// The plane of the request, or the symmetry plane of the part.
fn plane_of(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<SurfacingGeometryRef, DomainError> {
    if let Some(plane) = source.plane(doc, PLANE)? {
        return Ok(plane);
    }
    let active = doc.symmetry_state().work_plane_ref;
    let plane = resolve_origin_or_work_plane(doc, &active, &source.label(PLANE))?;
    plane_reference(doc, plane)
}

fn read_align(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    request: &SymmetryPlaneAlign,
    plane: &SurfacingGeometryRef,
) -> Result<SymmetryAlign, DomainError> {
    let projects = request.project_for_position.as_deref();
    let scale = &request.tangent_scale;
    let align = SymmetryAlign {
        plane: read_plane(doc, source, plane)?,
        edge: read_edge(source)?,
        continuity: read_continuity(source)?,
        project_position: projects.copied().unwrap_or(true),
        tangent_scale: eval_scalar_expr_or(doc, scale, 1.0, &source.label(SCALE))?,
    };
    require_effect(source, &align)?;
    Ok(align)
}

fn read_plane(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    plane: &SurfacingGeometryRef,
) -> Result<SymmetryPlane, DomainError> {
    let frame = resolve_work_plane_ref(&doc.to_eval_snapshot(), plane);
    let plane = frame.and_then(|(origin, normal)| SymmetryPlane::new(origin, normal));
    plane.map_err(|cause| wire_err(source.label(PLANE), cause))
}

fn read_continuity(source: SourceArgs<'_>) -> Result<ContinuityOrder, DomainError> {
    let name = source.text(CONTINUITY).unwrap_or("g1");
    parse_continuity_str(name, &source.label(CONTINUITY))
}

fn read_edge(source: SourceArgs<'_>) -> Result<Option<SurfaceBoundaryEdge>, DomainError> {
    if source.text(EDGE).is_none() {
        return Ok(None);
    }
    let name = source.choice(EDGE, &EDGES)?;
    let found = EDGES.iter().zip(SIDES).find(|((_, it), _)| *it == name);
    Ok(found.map(|(_, side)| side))
}

fn require_effect(source: SourceArgs<'_>, align: &SymmetryAlign) -> Result<(), DomainError> {
    let scale = align.tangent_scale;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(wire_err(
            format!("{} {scale}", source.label(SCALE)),
            "more than 0",
        ));
    }
    if align.continuity == ContinuityOrder::G0Position && !align.project_position {
        return Err(wire_err(
            format!("{} false with g0", source.label(PROJECT)),
            "true, because g0 changes only the position",
        ));
    }
    Ok(())
}
