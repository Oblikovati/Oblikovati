// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of an Unwrap.
use crate::{
    feature::unwrap::{UnwrapAlignment, UnwrapDefinition, UnwrapRecipe},
    features::{
        add_registry::AddedFeature,
        feature_args::{contract_args, named_arg},
        spec::prelude::*,
    },
};
use oblikovati_api::wire::featureargs::Unwrap;

/// Make the flat pattern of one face. The kernel refuses a face that it cannot unfold exactly.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let args: Unwrap = contract_args(v, featureargs::KIND_UNWRAP)?;
    let face = decode_wire_ref(&args.face_ref, "faceRef")?;
    let part = eval.evaluate(doc)?;
    let recipe = UnwrapRecipe {
        version: 1,
        target_body: owner_body_for_face(&part, &face, "faceRef")?,
        faces: vec![face],
        alignment_vertex: None,
        auto_face_chain: false,
        merge_result_body: true,
        alignment: named_arg(v, "alignment", &UnwrapAlignment::ALL.map(named), "unwrap")?,
        linear_result_edges: Vec::new(),
        rigid_result_edges: Vec::new(),
        seam_edges: Vec::new(),
    };
    let unwrap =
        UnwrapDefinition::from_recipe(&recipe).map_err(|cause| wire_err("unwrap", cause))?;
    Ok((
        json_name(v, "Unwrap"),
        PartFeatureDefinition::Unwrap(Box::new(unwrap)),
    ))
}

fn named(alignment: UnwrapAlignment) -> (&'static str, UnwrapAlignment) {
    (alignment.label(), alignment)
}
