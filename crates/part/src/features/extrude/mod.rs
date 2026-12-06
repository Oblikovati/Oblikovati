// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Extrude` (alias `"E"`, shortcut `"Shift+E"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::SketchPrismDefinition,
        work_geometry::{DatumAngle, DatumLength},
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            first_scalar_f64, json_f64, json_name, resolve_profile, scalar, scalar_f64_at, wire_err,
        },
    },
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{
        EditFeatureArgs, FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
use serde_json::Value;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add an Extrude feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit an Extrude feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect an Extrude feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "profiles",
        label: "Profiles",
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Toggle {
        id: "multi_profile",
        label: "Multi-Profile Solid",
        default_checked: false,
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "extent",
        label: "Extent",
        options: &["Distance", "ThroughAll", "ToNext", "ToFace", "Symmetric"],
        default_selected: "Distance",
        radio: false,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper Angle",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_selected: "NewBody",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "apply_next",
        label: "Apply & Continue",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "input",
        title: "Input Geometry",
        collapsed: false,
        fields: INPUT_FIELDS,
    },
    SectionBlueprint {
        id: "behavior",
        title: "Behavior",
        collapsed: false,
        fields: BEHAVIOR_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Create.Extrude",
        label: "Extrude",
        tab: "3D Model",
        category: "Create",
        alias: "E",
        primary_word: "EXTRUDE",
        aliases: &["EXT"],
        syntax: "EXTRUDE (profile) <distance> [Join|Cut|Intersect|NewBody]",
        prompt: "Select profile and enter extrusion distance",
        options: &["Join", "Cut", "Intersect", "NewBody", "Symmetric"],
        default_chord: Some("Shift+E"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("distance"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (sk, sel) = resolve_profile(doc, v)?;
    let taper = json_f64(v, "taperDeg").unwrap_or(0.0).to_radians();
    let dist = resolve_extrude_distance(doc, v);
    let mut def = PartFeatureDefinition::extrude_new_body(sk, sel, 1.0, taper)?;
    if let PartFeatureDefinition::SketchPrism(prism) = &mut def {
        let mut recipe = prism.recipe();
        recipe.displacement[2] = dist;
        let updated = SketchPrismDefinition::from_recipe(&recipe)
            .map_err(|e| wire_err("extrude distance", e))?;
        **prism = updated;
    }
    Ok((json_name(v, "Extrusion"), def))
}

fn resolve_extrude_distance(doc: &PartDocument, v: &Value) -> DatumLength {
    if let Some(name) = v.get("distance").and_then(Value::as_str)
        && let Some(pid) = doc.parameters().find(name.trim())
    {
        return DatumLength::Parameter(pid);
    }
    DatumLength::Constant(json_f64(v, "distance").unwrap_or(1.0))
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return InitialPanelValues::new();
    };
    let depth = resolved_depth(d, params);
    let taper = resolved_taper_deg(d, params);
    let profile = format!("sketch:{}", d.sketch().0);
    panel_map([
        ("profiles", sel_val(vec![profile])),
        (
            "multi_profile",
            PanelValue::Toggle(!d.additional_outputs().is_empty()),
        ),
        ("distance", expr_val(depth, "cm")),
        ("taper", expr_val(taper, "deg")),
    ])
}

fn resolved_taper_deg(d: &SketchPrismDefinition, params: &ParameterSheet) -> f64 {
    d.taper()
        .and_then(|a| a.resolve(params).ok())
        .unwrap_or(0.0)
        .to_degrees()
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return Vec::new();
    };
    let mut out = vec![scalar(0, "Distance", "cm", resolved_depth(d, params))];
    if let Some(taper) = d.taper().and_then(|a| a.resolve(params).ok()) {
        out.push(scalar(1, "Taper", "deg", taper.to_degrees()));
    }
    out
}

fn apply_edit(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return Err(wire_err("edit extrude", "SketchPrism definition"));
    };
    let mut recipe = d.recipe();
    let val = first_scalar_f64(req)?;
    let unit = unit_displacement(d, doc.parameters());
    recipe.displacement = unit.map(|c| DatumLength::Constant(c * val));
    let base =
        SketchPrismDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit extrude", e))?;
    let updated = apply_optional_taper(base, scalar_f64_at(req, 1))?;
    Ok(PartFeatureDefinition::SketchPrism(Box::new(updated)))
}

fn apply_optional_taper(
    base: SketchPrismDefinition,
    taper_deg: Option<f64>,
) -> Result<SketchPrismDefinition, DomainError> {
    let Some(deg) = taper_deg else {
        return Ok(base);
    };
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit taper", e))?;
    base.with_taper(Some(angle))
        .map_err(|e| wire_err("edit taper", e))
}

fn resolved_depth(d: &SketchPrismDefinition, params: &ParameterSheet) -> f64 {
    let vec = d.displacement().map(|l| l.resolve(params).unwrap_or(0.0));
    crate::vec3::norm(vec)
}

fn unit_displacement(d: &SketchPrismDefinition, params: &ParameterSheet) -> [f64; 3] {
    let vec = d.displacement().map(|l| l.resolve(params).unwrap_or(0.0));
    let len = crate::vec3::norm(vec);
    if len > crate::tolerances::DIRECTION_TOL {
        return [vec[0] / len, vec[1] / len, vec[2] / len];
    }
    [0.0, 0.0, 1.0]
}
