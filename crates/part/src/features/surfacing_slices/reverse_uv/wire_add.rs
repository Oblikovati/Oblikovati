// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Reverse Surface UV.
use super::{super::source_args::SourceArgs, CHANGES, OPERATION, OPERATIONS, TARGET};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_fillets::resolve_set_surface,
        wire_surfacing_refs::{finalize_with_refs, single_body_refs},
    },
};
use oblikovati_api::wire::featureargs::{self, KIND_REVERSE_SURFACE_UV, ReverseSurfaceUV};
use serde_json::Value;

/// The start of the name of a new feature.
const NAME: &str = "ReverseSurfaceUv";

pub(crate) const REVERSE_UV_ARGS: ArgTable = ArgTable {
    choice: &[(
        OPERATION,
        &[OPERATIONS[0].1, OPERATIONS[1].1, OPERATIONS[2].1],
    )],
    ..ArgTable::of(fields_of::<featureargs::ReverseSurfaceUV>)
};

/// Change the directions of one surface of the part in its place.
pub(crate) fn add_reverse_uv(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_REVERSE_SURFACE_UV;
    let request = serde_json::from_value(args.clone());
    let request: ReverseSurfaceUV = request.map_err(|cause| wire_err(kind, cause))?;
    let source = SourceArgs { args, kind };
    let name = source.choice(OPERATION, &OPERATIONS)?;
    let place = OPERATIONS.iter().position(|(_, it)| *it == name);
    let target = [request.target];
    let target = resolve_set_surface(doc, eval, Some(&target), &source.label(TARGET))?;
    let op = SurfacingOperation::ReverseUv {
        base_surface: target.patch,
        change: CHANGES[place.unwrap_or_default()],
    };
    let (_, made) = finalize_with_refs(doc, kind, op, single_body_refs(target.geom_ref))?;
    Ok((NAME.into(), made))
}
