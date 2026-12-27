// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of the Rail, Square, and Revolve surfaces.
use super::{super::curve_input::CurveInputs, KIND_RAIL, KIND_REVOLVE, KIND_SQUARE};
use crate::{
    feature::surfacing_feature::{SurfacingOperation, orient_square_quad_curves},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::finalize_with_refs,
    },
};
use serde_json::Value;

pub(crate) const RAIL_ARGS: ArgTable = ArgTable {
    text: &["crown"],
    object: &["profile", "rail1", "rail2"],
    ..NO_ARGS
};

pub(crate) const SQUARE_ARGS: ArgTable = ArgTable {
    text: &["crown"],
    object: &["c0", "c1", "d0", "d1"],
    ..NO_ARGS
};

pub(crate) const REVOLVE_ARGS: ArgTable = ArgTable {
    text: &["angle"],
    list: &["axisOrigin", "axisDirection"],
    object: &["profile"],
    ..NO_ARGS
};

/// Validate the surface now: the feature holds only operations that make a surface.
fn finish(mut curves: CurveInputs<'_>, operation: SurfacingOperation) -> AddedFeature {
    let kind = curves.kind;
    let made = operation.build_patch();
    made.map_err(|cause| wire_err(kind, format!("curves that make a surface: {cause}")))?;
    let references = curves.references()?;
    finalize_with_refs(curves.doc, kind, operation, references)
}

fn crown(curves: &CurveInputs<'_>) -> Result<f64, DomainError> {
    let source = curves.source();
    match source.text("crown") {
        None => Ok(0.0),
        Some(_) => source.length(curves.doc, "crown"),
    }
}

/// Move a profile along one rail, or between two rails.
pub(crate) fn add_rail(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let mut curves = CurveInputs::new(doc, eval, args, KIND_RAIL);
    let operation = SurfacingOperation::Rail {
        profile: curves.curve("profile")?,
        rail_1: curves.curve("rail1")?,
        rail_2: curves.optional_curve("rail2")?,
        crown: crown(&curves)?,
        continuity: None,
        parallel: false,
    };
    finish(curves, operation)
}

/// Fill the region between two opposite curves and the two curves that connect them.
pub(crate) fn add_square(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let mut curves = CurveInputs::new(doc, eval, args, KIND_SQUARE);
    let mut side = |key| curves.curve(key);
    let sides = [side("c0")?, side("c1")?, side("d0")?, side("d1")?];
    let (c0, c1, d0, d1) = orient_square_quad_curves(sides.each_ref());
    let operation = SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown: crown(&curves)?,
        boundary_continuity: None,
    };
    finish(curves, operation)
}

/// Turn a profile about an axis.
pub(crate) fn add_revolve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let mut curves = CurveInputs::new(doc, eval, args, KIND_REVOLVE);
    let source = curves.source();
    let angle = source.text("angle").unwrap_or_default();
    let angle = eval_angle_expr_rad(curves.doc, angle, &source.label("angle"), 360.0);
    let operation = SurfacingOperation::Revolve {
        profile: curves.curve("profile")?,
        axis_origin: source.vector("axisOrigin")?.unwrap_or_default(),
        axis_dir: source.vector("axisDirection")?.unwrap_or([0.0, 0.0, 1.0]),
        angle_rad: angle?,
    };
    finish(curves, operation)
}
