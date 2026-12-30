// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Freeform Face and Convert to Freeform.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources},
    KIND_CONVERT, KIND_FACE,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, GridSpacing, SurfacingEvalOptions, SurfacingGeometryRef,
        SurfacingInputRefs, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{ResolvedSurfaceInput, resolve_canonical_surface, single_body_refs},
    },
    surfacing::subd::spaced_cage,
    vec3,
};
use serde_json::Value;

pub(crate) const FACE_ARGS: ArgTable = ArgTable {
    list: &["corners"],
    ..NO_ARGS
};

pub(crate) const CONVERT_ARGS: ArgTable = ArgTable {
    integer: &["facesLength", "facesWidth"],
    text: &["surface", "deviationLength", "deviationWidth"],
    ..NO_ARGS
};

/// Faces in each direction when the caller gives no number.
const GRID_FACES: usize = 4;
/// All faces of these cages are regular, thus each gives one exact smooth face as it is.
const SMOOTH_LEVELS: usize = 0;

fn cage(vertices: Vec<[f64; 3]>, faces: Vec<Vec<usize>>) -> SurfacingOperation {
    SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels: SMOOTH_LEVELS,
        edge_creases: Vec::new(),
        vertex_creases: Default::default(),
    }
}

/// Make a cage with one face from its four corners.
pub(crate) fn add_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let corners = parse_face_corners(args)?;
    let operation = cage(corners.to_vec(), vec![vec![0, 1, 2, 3]]);
    let settings = (None, SurfacingEvalOptions::default());
    let refs = SurfacingInputRefs::default();
    finalize_from_sources((doc, eval), KIND_FACE, operation, refs, settings)
}

fn parse_face_corners(args: &Value) -> Result<[[f64; 3]; 4], DomainError> {
    let source = SourceArgs {
        args,
        kind: KIND_FACE,
    };
    let given = args.get("corners").cloned().unwrap_or_default();
    let label = format!("{} {given}", source.label("corners"));
    let corners: [[f64; 3]; 4] =
        serde_json::from_value(given).map_err(|cause| wire_err(&label, cause))?;
    if !goes_around(&corners) {
        let msg = "four corners in the order around a face without an inward corner";
        return Err(wire_err(label, msg));
    }
    Ok(corners)
}

/// Each corner turns to the same side. Two equal corners, or crossed sides, do not.
fn goes_around(corners: &[[f64; 3]; 4]) -> bool {
    let diagonal = |a: usize, b: usize| vec3::sub(corners[b], corners[a]);
    let normal = vec3::cross(diagonal(0, 2), diagonal(1, 3));
    (0..4).all(|at| {
        let [before, after] = [(at + 3) % 4, (at + 1) % 4];
        let turn = vec3::cross(diagonal(before, at), diagonal(at, after));
        vec3::dot(turn, normal) > 0.0
    })
}

/// The number of faces and the deviation in cm of one direction. It has one of them.
fn direction_spacing(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    [count, deviation]: [&str; 2],
) -> Result<(usize, Option<f64>), DomainError> {
    let faces = source.count(count, GRID_FACES)?;
    if source.text(deviation).is_none() {
        return Ok((faces, None));
    }
    let limit = source.length(doc, deviation)?;
    let refused = |expected: &str| wire_err(source.label(deviation), expected);
    if source.args.get(count).is_some_and(|given| !given.is_null()) {
        return Err(refused(&format!("no value together with {count}")));
    }
    if limit <= 0.0 {
        return Err(refused(&format!("more than 0, not {limit} cm")));
    }
    Ok((faces, Some(limit)))
}

fn grid_spacing(doc: &PartDocument, source: SourceArgs<'_>) -> Result<GridSpacing, DomainError> {
    let length = direction_spacing(doc, source, ["facesLength", "deviationLength"])?;
    let width = direction_spacing(doc, source, ["facesWidth", "deviationWidth"])?;
    Ok(([length.0, width.0], [length.1, width.1]))
}

const fn grid_recipe((faces, deviation_cm): GridSpacing) -> CurveEditRecipe {
    CurveEditRecipe::FreeformGrid {
        faces,
        deviation_cm,
    }
}

/// Make a cage whose smooth surface goes through points of the selected face.
pub(crate) fn add_converted(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_CONVERT,
    };
    let spacing = grid_spacing(doc, source)?;
    let label = source.label("surface");
    let surface = resolve_untrimmed_surface(doc, eval, &source, &label)?;
    let made = spaced_cage(&surface.patch, spacing);
    let (verts, cage_faces) = made.map_err(|cause| wire_err(&label, cause))?;
    let refs = single_body_refs(surface.geom_ref);
    let opts = (Some(grid_recipe(spacing)), SurfacingEvalOptions::default());
    let cage = cage(verts, cage_faces);
    finalize_from_sources((doc, eval), KIND_CONVERT, cage, refs, opts)
}

fn resolve_untrimmed_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: &SourceArgs<'_>,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let key = source.required("surface")?;
    let surface = resolve_canonical_surface(doc, eval, 0, key, "", label)?;
    if is_trimmed(&surface) {
        return Err(wire_err(label, "a face with four sides and no trims"));
    }
    Ok(surface)
}

fn is_trimmed(surface: &ResolvedSurfaceInput) -> bool {
    let face_index = match &surface.geom_ref {
        Some(SurfacingGeometryRef::SurfaceBody { face_index, .. }) => *face_index,
        _ => 0,
    };
    let face = surface
        .body
        .as_ref()
        .and_then(|body| body.faces.get(face_index));
    face.is_some_and(|face| !face.loops.is_empty())
}
