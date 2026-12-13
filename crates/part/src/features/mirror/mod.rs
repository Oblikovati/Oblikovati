// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Pattern.Mirror` (alias `"MIR"`).

mod wire_parse;

use self::wire_parse::{
    build_feature_mirror_recipe, build_solid_mirror_from_wire, parse_mirror_mode,
    parse_mirror_plane,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        mirror::{MirrorDefinition, MirrorMode, MirrorSolidOperation},
        part::PartFeatureDefinition,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
        },
        wire_helpers::{first_scalar_f64, json_name, scalar, wire_err},
    },
};
use oblikovati_api::{
    types::SMALL_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Mirror feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Mirror feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Mirror feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "sources",
        label: "Features / Solid",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "mirror_plane",
        label: "Mirror Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Mirror Mode",
        options: &["Features", "Solid"],
        default_selected: "Solid",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "operation",
        label: "Solid Output",
        options: &["NewSolid", "Join"],
        default_selected: "NewSolid",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "mirror",
    title: "Mirror",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Pattern.Mirror",
        label: "Mirror",
        tab: "3D Model",
        category: "Pattern",
        alias: "MIR",
        primary_word: "MIRRORBODY",
        aliases: &["MIRROR"],
        syntax: "MIRRORBODY (body) (plane) [Features|Solid] [NewSolid|Join]",
        prompt: "Select solid or features and mirror plane",
        options: &["Features", "Solid", "NewSolid", "Join"],
        default_chord: None,
        button_style: SMALL_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: false,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let plane = parse_mirror_plane(doc, v)?;
    let recipe = match parse_mirror_mode(v)? {
        MirrorMode::Features => build_feature_mirror_recipe(doc, v, plane)?,
        MirrorMode::Solid => build_solid_mirror_from_wire(doc, eval, v, plane)?,
    };
    let def = MirrorDefinition::new(recipe).map_err(|e| wire_err("mirror", e))?;
    Ok((
        json_name(v, "Mirror"),
        PartFeatureDefinition::Mirror(Box::new(def)),
    ))
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Mirror(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let plane = r
        .plane_ref
        .as_ref()
        .map_or_else(|| format!("plane:{:?}", r.origin), |p| format!("{p:?}"));
    let (mode, op) = mirror_labels(r.mode, r.solid_operation);
    panel_map([
        ("sources", sel_val(mirror_source_tags(d))),
        ("mirror_plane", sel_val(vec![plane])),
        ("mode", PanelValue::Choice(mode.into())),
        ("operation", PanelValue::Choice(op.into())),
    ])
}

fn mirror_labels(mode: MirrorMode, op: MirrorSolidOperation) -> (&'static str, &'static str) {
    let m = if mode == MirrorMode::Features {
        "Features"
    } else {
        "Solid"
    };
    let o = if op == MirrorSolidOperation::Join {
        "Join"
    } else {
        "NewSolid"
    };
    (m, o)
}

fn mirror_source_tags(d: &MirrorDefinition) -> Vec<String> {
    let r = d.recipe();
    if r.sources.is_empty() {
        let sources = d.solid_body_sources();
        if sources.is_empty() {
            return vec!["body:0".into()];
        }
        return sources.iter().map(|id| format!("body:{}", id.0)).collect();
    }
    r.sources
        .iter()
        .map(|id| format!("feature:{}", id.0))
        .collect()
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Mirror(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    let offset = crate::vec3::dot(r.origin, unit_normal(r.normal));
    vec![scalar(0, "Plane Offset", "cm", offset)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Mirror(d) = def else {
        return Err(wire_err("edit mirror", "Mirror definition"));
    };
    let offset = first_scalar_f64(req)?;
    let mut recipe = d.recipe().clone();
    let n = unit_normal(recipe.normal);
    recipe.origin = [n[0] * offset, n[1] * offset, n[2] * offset];
    let updated = MirrorDefinition::new(recipe).map_err(|e| wire_err("edit mirror", e))?;
    Ok(PartFeatureDefinition::Mirror(Box::new(updated)))
}

fn unit_normal(normal: [f64; 3]) -> [f64; 3] {
    let len = crate::vec3::norm(normal);
    if len > crate::tolerances::DIRECTION_TOL {
        return [normal[0] / len, normal[1] / len, normal[2] / len];
    }
    [1.0, 0.0, 0.0]
}
