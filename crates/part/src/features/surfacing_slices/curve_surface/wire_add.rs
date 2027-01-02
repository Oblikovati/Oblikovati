// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of the Rail and Square surfaces.
use super::{super::curve_input::CurveInputs, KIND_SQUARE, rail_options, square_options};
use crate::{
    feature::surfacing_feature::{
        SurfacingEvalOptions, SurfacingOperation, orient_square_quad_curves,
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{finalize_with_eval_options, finalize_with_refs},
    },
    surfacing::primary_surfaces::SquareFill,
};
use serde_json::Value;

pub(crate) const RAIL_ARGS: ArgTable = ArgTable {
    text: rail_options::TEXT_ARGS,
    number: rail_options::NUMBER_ARGS,
    boolean: rail_options::SWITCH_ARGS,
    list: &["moreProfiles"],
    object: &["profile", "rail1", "rail2"],
    ..NO_ARGS
};

pub(crate) const SQUARE_ARGS: ArgTable = ArgTable {
    text: square_options::TEXT_ARGS,
    number: square_options::NUMBER_ARGS,
    boolean: square_options::SWITCH_ARGS,
    object: &["c0", "c1", "d0", "d1"],
    ..NO_ARGS
};

/// Validate the surface now: the feature holds only operations that make a surface.
pub(super) fn finish(mut curves: CurveInputs<'_>, operation: SurfacingOperation) -> AddedFeature {
    let kind = curves.kind;
    let made = operation.build_patch();
    made.map_err(|cause| wire_err(kind, format!("curves that make a surface: {cause}")))?;
    let references = curves.references()?;
    finalize_with_refs(curves.doc, kind, operation, references)
}

pub(super) fn crown(curves: &CurveInputs<'_>) -> Result<f64, DomainError> {
    let source = curves.source();
    match source.text("crown") {
        None => Ok(0.0),
        Some(_) => source.length(curves.doc, "crown"),
    }
}

/// Fill the region between two opposite curves and the two curves that connect them.
pub(crate) fn add_square(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let mut curves = CurveInputs::new(doc, eval, args, KIND_SQUARE);
    let fill = square_options::read_fill(curves.source(), curves.doc)?;
    let operation = square_operation(&mut curves, fill)?;
    let references = curves.references()?;
    let own = &references.sketch_curve_refs;
    let options = SurfacingEvalOptions {
        boundary_options: Some(square_options::neighbours(&mut curves, &fill, own)?),
        ..Default::default()
    };
    finalize_with_eval_options(curves.doc, KIND_SQUARE, operation, references, options)
}

fn square_operation(
    curves: &mut CurveInputs<'_>,
    fill: SquareFill,
) -> Result<SurfacingOperation, DomainError> {
    let mut side = |key| curves.curve(key);
    let sides = [side("c0")?, side("c1")?, side("d0")?, side("d1")?];
    let (c0, c1, d0, d1) = orient_square_quad_curves(sides.each_ref());
    Ok(SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown: crown(curves)?,
        boundary_continuity: None,
        fill,
    })
}
