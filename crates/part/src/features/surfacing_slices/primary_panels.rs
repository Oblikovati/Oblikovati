// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the boundary, ruled, network, and fit surfaces as API arguments (#4308).
use super::{
    panel_parts::{choice, number, operation, quantity, toggle},
    primary_values::RULINGS,
};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::featureargs::{
    KIND_FIT_SURFACE, KIND_NETWORK_SURFACE, KIND_RULED_SURFACE,
};
use serde_json::json;

pub(super) const RULING_OPTS: &[&str] = &["Normal", "Tangent", "Sweep"];

pub(super) const RULED_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "ruled_surface",
    title: "Ruled Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "edges",
            label: "Edges or Profile",
            kind: SelectorKind::Edge,
            min_count: 1,
            max_count: None,
        },
        toggle("chain", "Automatic Edge Chain", true),
        choice("type", "Type", RULING_OPTS, "Normal"),
        quantity("distance", "Distance", Dimension::Length, "2.0 cm"),
        quantity("draftAngle", "Angle", Dimension::Angle, "0 deg"),
        FieldBlueprint::Selector {
            id: "direction",
            label: "Sweep Direction",
            kind: SelectorKind::Axis,
            min_count: 0,
            max_count: Some(1),
        },
        toggle("flip", "Flip", false),
    ],
}];

pub(super) const NETWORK_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "network_surface",
        title: "Network Surface",
        collapsed: false,
        fields: &[
            FieldBlueprint::Selector {
                id: "uCurves",
                label: "U Curves",
                kind: SelectorKind::Curve,
                min_count: 2,
                max_count: None,
            },
            FieldBlueprint::Selector {
                id: "vCurves",
                label: "V Curves",
                kind: SelectorKind::Curve,
                min_count: 0,
                max_count: None,
            },
        ],
    },
    super::skin::SECTION,
];

pub(super) const FIT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fit_surface",
    title: "Fit Surface",
    collapsed: false,
    fields: &[
        FieldBlueprint::Selector {
            id: "body",
            label: "Mesh or Surface",
            kind: SelectorKind::Body,
            min_count: 1,
            max_count: Some(1),
        },
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        quantity("nu", "Control Vertices U", Dimension::Unitless, "4"),
        quantity("nv", "Control Vertices V", Dimension::Unitless, "4"),
    ],
}];

pub(super) fn ruled_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = match input.sketch_profile("edges")? {
        Some(profile) => profile,
        None => {
            json!({ "sketchIndex": 0, "profileIndex": 0, "edgeRefs": input.edges_or_iso("edges")? })
        }
    };
    let ruling = input.choice_as("type", RULINGS)?;
    match ruling {
        "sweep" => args["direction"] = json!(input.axis("direction")?.direction),
        _ => input.not_applicable(&["direction"]),
    }
    args["type"] = json!(ruling);
    args["distance"] = json!(input.expression("distance")?);
    args["draftAngle"] = json!(input.expression("draftAngle")?);
    args["flip"] = json!(input.toggle("flip")?);
    args["automaticEdgeChain"] = json!(input.toggle("chain")?);
    Ok(PanelRequest::feature(KIND_RULED_SURFACE, args))
}

pub(super) fn network_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let across = match input.picks("vCurves")?.is_empty() {
        true => Vec::new(),
        false => input.curves("vCurves")?,
    };
    let along = input.curves("uCurves")?;
    let counts = (along.len(), across.len());
    let mut args = json!({
        "uCurves": null,
        "vCurves": null,
        "uCurveRefs": along,
        "vCurveRefs": across,
    });
    super::skin::add_options(input, &mut args, counts)?;
    Ok(PanelRequest::feature(KIND_NETWORK_SURFACE, args))
}

pub(super) fn fit_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({
        "cloud": hex_key(&input.single_body("body")?),
        "degree": input.count("degree")?,
        "nu": input.count("nu")?,
        "nv": input.count("nv")?,
    });
    Ok(PanelRequest::feature(KIND_FIT_SURFACE, args))
}

fn fit_source_token(surface: &SurfacingFeatureDefinition) -> Vec<String> {
    surface
        .input_refs()
        .body_refs
        .first()
        .and_then(|source| source.bound_feature_id())
        .map(|id| format!("body:{}", id.0))
        .into_iter()
        .collect()
}

pub(super) fn hydrate_fit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return InitialPanelValues::new();
    };
    let spans = surface.mesh_options().and_then(|o| o.target_spans);
    let (Some(SurfacingOperation::MeshSurface { iterations, .. }), Some([nu, nv])) =
        (operation(def), spans)
    else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("body", sel_val(fit_source_token(surface))),
        ("degree", number(f64::from(*iterations))),
        ("nu", number(nu as f64)),
        ("nv", number(nv as f64)),
    ])
}
