// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of `alignSurface` that tell how far the change goes and how long the tangents are
//! (#4405).
use super::{build_align_op, with_moved_slave};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::surfacing_feature::SurfacingOperation,
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{eval_scalar_expr_or, resolve_surface_in},
    },
    surfacing::align_rebuild::{AlignSpread, TangentLine, tangent_lines},
};
use oblikovati_api::wire::featureargs::{AlignSurface, KIND_ALIGN_SURFACE, SurfacingEntityRef};
use oblikovati_foundation::DomainError;
use serde_json::Value;

pub(super) fn parse_spread(args: &AlignSurface) -> Result<AlignSpread, DomainError> {
    let extra_rows = usize::try_from(args.blend_rows).map_err(|_| {
        let label = format!("alignSurface.blendRows {}", args.blend_rows);
        wire_err(label, "0 or a larger number")
    })?;
    Ok(AlignSpread {
        extra_rows,
        range: parse_range(args)?,
    })
}

/// The fractions belong to the partial mode, and without it they must not get lost.
fn parse_range(args: &AlignSurface) -> Result<Option<[f64; 2]>, DomainError> {
    let given = [&args.partial_start, &args.partial_end].map(|end| end.as_deref().copied());
    let [start, end] = [given[0].unwrap_or(0.0), given[1].unwrap_or(1.0)];
    let is_off = args.partial_mode != "general";
    let refused = |expected| {
        let label = format!("alignSurface.partialStart {start} with partialEnd {end}");
        Err(wire_err(label, expected))
    };
    match (is_off, [start, end] == [0.0, 1.0]) {
        (true, true) => Ok(None),
        (true, false) => refused("no values without the partial mode general"),
        _ if !(0.0 <= start && start < end && end <= 1.0) => refused("0 <= start < end <= 1"),
        _ => Ok(Some([start, end])),
    }
}

/// An end without a value has the scale of the complete edge. Two equal ends are one scale.
pub(super) fn parse_scale_ends(
    doc: &PartDocument,
    args: &AlignSurface,
    scale: f64,
) -> Result<Option<[f64; 2]>, DomainError> {
    let end = |raw: &str, name: &str| {
        eval_scalar_expr_or(doc, raw, scale, &format!("alignSurface.{name}"))
    };
    let ends = [
        end(&args.tangent_scale_start, "tangentScaleStart")?,
        end(&args.tangent_scale_end, "tangentScaleEnd")?,
    ];
    Ok((ends != [scale; 2]).then_some(ends))
}

/// The tangents at the ends of the alignment that a panel asks for.
pub(crate) fn panel_tangent_lines(
    place: (&PartDocument, &EvaluatedPart),
    args: &Value,
) -> Result<Vec<TangentLine>, DomainError> {
    let args: AlignSurface =
        serde_json::from_value(args.clone()).map_err(|e| wire_err(KIND_ALIGN_SURFACE, e))?;
    let args = with_moved_slave(args);
    let surface = |feature_id, key: &str| {
        let selector = SurfacingEntityRef {
            feature_id,
            reference_key: key.trim().to_owned(),
            ..Default::default()
        };
        resolve_surface_in(place, &selector, KIND_ALIGN_SURFACE).map(|found| found.patch)
    };
    let fixed = surface(args.master_feature_id, &args.master_face_key)?;
    let moved = surface(args.slave_feature_id, &args.slave_face_key)?;
    lines_of(&build_align_op(place.0, &args, fixed, moved)?)
}

fn lines_of(operation: &SurfacingOperation) -> Result<Vec<TangentLine>, DomainError> {
    let SurfacingOperation::AlignSurface {
        master_surface,
        master_edge,
        slave_surface,
        slave_edge,
        continuity,
        options,
        ..
    } = operation
    else {
        return Ok(Vec::new());
    };
    let sides = [(master_surface, *master_edge), (slave_surface, *slave_edge)];
    let lines = tangent_lines(sides, *continuity, options.unwrap_or_default());
    lines.map_err(|cause| wire_err(KIND_ALIGN_SURFACE, cause))
}
