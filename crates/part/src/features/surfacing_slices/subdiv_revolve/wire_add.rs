// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Subdiv Revolve.
use super::{
    super::{
        curve_input::followed_curves,
        source_args::{SourceArgs, finalize_from_sources},
    },
    AXES, DIRECTIONS, KIND_SUBDIV_REVOLVE, PROFILE_SEGMENTS, RADIAL_SEGMENTS,
};
use crate::{
    feature::surfacing_feature::{
        CageRevolve, CurveEditRecipe, SurfacingEvalOptions, SurfacingOperation,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
    },
    surfacing::NurbsCurve3D,
};
use serde_json::Value;

pub(crate) const SUBDIV_REVOLVE_ARGS: ArgTable = ArgTable {
    integer: &["radialSegments", "profileSegments"],
    text: &["sweepStart", "sweepEnd"],
    object: &["curve"],
    choice: &[("axis", &[AXES[0].1, AXES[1].1, AXES[2].1])],
    ..NO_ARGS
};

/// Make a cage from a curve of the part that turns about a principal axis.
pub(crate) fn add_revolved_cage(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_SUBDIV_REVOLVE,
    };
    let revolve = read_revolve(doc, source)?;
    let (curve, refs) = followed_curves(doc, eval, source, ("curve", &[]))?;
    let cage = cage_operation(revolve, &curve)?;
    let recipe = Some(CurveEditRecipe::CageRevolve { revolve });
    let opts = (recipe, SurfacingEvalOptions::default());
    finalize_from_sources((doc, eval), KIND_SUBDIV_REVOLVE, cage, refs, opts)
}

fn cage_operation(
    revolve: CageRevolve,
    profile: &NurbsCurve3D,
) -> Result<SurfacingOperation, DomainError> {
    let cage = revolve.cage(profile);
    let (vertices, faces, subdiv_levels) =
        cage.map_err(|cause| wire_err(KIND_SUBDIV_REVOLVE, cause))?;
    Ok(SurfacingOperation::SubdSurface {
        vertices,
        faces,
        subdiv_levels,
        edge_creases: Vec::new(),
        vertex_creases: Default::default(),
    })
}

fn read_revolve(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CageRevolve, DomainError> {
    let axis = match source.text("axis") {
        None => "z",
        Some(_) => source.choice("axis", &AXES)?,
    };
    let place = AXES.iter().position(|(_, name)| *name == axis);
    let angle = |key: &str, default: f64| {
        let text = source.text(key).unwrap_or_default();
        eval_angle_expr_rad(doc, text, &source.label(key), default)
    };
    Ok(CageRevolve {
        axis: DIRECTIONS[place.unwrap_or_default()],
        sweep_rad: [angle("sweepStart", 0.0)?, angle("sweepEnd", 360.0)?],
        radial_segments: source.count("radialSegments", RADIAL_SEGMENTS)?,
        profile_segments: source.count("profileSegments", PROFILE_SEGMENTS)?,
    })
}
