// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Revolve` (alias `"R"`, shortcut `"Shift+R"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition, sketch_revolve::SketchRevolveDefinition,
        work_geometry::DatumAngle,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            dto::{parse_thin_feature_value, resolve_open_or_closed_profile},
            first_scalar_f64, json_angle_rad, json_bool, json_name, json_u64, resolve_profile,
            scalar, wire_err,
        },
    },
    sketch::SketchEntityId,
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Revolve feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Revolve feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Revolve feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "profile",
        label: "Profile",
        kind: SelectorKind::Profile,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Selector {
        id: "axis",
        label: "Axis",
        kind: SelectorKind::Axis,
        min_count: 1,
        max_count: Some(1),
    },
];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Quantity {
        id: "angle",
        label: "Angle",
        dimension: Dimension::Angle,
        default_expr: "360 deg",
    },
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_selected: "NewBody",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "surface",
        label: "Surface Output",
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
        command_id: "Create.Revolve",
        label: "Revolve",
        tab: "3D Model",
        category: "Create",
        alias: "R",
        primary_word: "REVOLVE",
        aliases: &["REV"],
        syntax: "REVOLVE (profile) (axis) <angle> [Full|Join|Cut|Surface]",
        prompt: "Select profile, axis, and revolution angle",
        options: &["NewBody", "Join", "Cut", "Intersect"],
        default_chord: Some("Shift+R"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 2,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("angle"),
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let thin = parse_thin_feature_value(doc, v)?;
    let (sk, sel) = resolve_revolve_profile(doc, v, thin.is_some())?;
    let rad = json_angle_rad(doc, v, "angleDeg", 360.0)?;
    let angle = DatumAngle::constant(rad).map_err(|e| wire_err("revolve angle", e))?;
    let def = build_revolve_def(sk, sel, angle, v)?
        .with_thin_feature(thin)
        .map_err(|e| wire_err("revolve thin", e))?;
    Ok((
        json_name(v, "Revolution"),
        PartFeatureDefinition::SketchRevolve(Box::new(def)),
    ))
}

fn resolve_revolve_profile(
    doc: &PartDocument,
    v: &Value,
    allow_open: bool,
) -> Result<
    (
        oblikovati_sketch::DocumentSketchId,
        crate::feature::sketch_prism::SketchPrismSelection,
    ),
    DomainError,
> {
    if !allow_open {
        return resolve_profile(doc, v);
    }
    let raw_sk = json_u64(v, "sketch")
        .or_else(|| json_u64(v, "sketchIndex"))
        .filter(|&id| id > 0)
        .ok_or_else(|| wire_err("sketch", "positive sketch id"))?;
    let idx = json_u64(v, "profileIndex").unwrap_or(0) as usize;
    let axis = json_u64(v, "axisEntity").map(SketchEntityId);
    let sk = oblikovati_sketch::DocumentSketchId(raw_sk);
    let sel = resolve_open_or_closed_profile(doc, sk, idx, axis, true)?;
    Ok((sk, sel))
}

fn build_revolve_def(
    sk: oblikovati_sketch::DocumentSketchId,
    sel: crate::feature::sketch_prism::SketchPrismSelection,
    angle: DatumAngle,
    v: &Value,
) -> Result<SketchRevolveDefinition, DomainError> {
    let mut def =
        SketchRevolveDefinition::new(sk, sel, angle).map_err(|e| wire_err("revolve", e))?;
    if let Some(axis) = json_u64(v, "axisEntity") {
        def = def
            .with_axis(SketchEntityId(axis))
            .map_err(|e| wire_err("revolve axis", e))?;
    }
    if json_bool(v, "surface").unwrap_or(false) {
        def = def.with_surface_output(true);
    }
    Ok(def)
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::SketchRevolve(d) = def else {
        return InitialPanelValues::new();
    };
    let deg = if d.is_full() {
        360.0
    } else {
        d.angle().resolve(params).unwrap_or(0.0).to_degrees()
    };
    let axis = d
        .axis()
        .map_or_else(|| "centerline".into(), |a| format!("axis:{}", a.0));
    panel_map([
        ("profile", sel_val(vec![format!("sketch:{}", d.sketch().0)])),
        ("axis", sel_val(vec![axis])),
        ("angle", expr_val(deg, "deg")),
        ("surface", PanelValue::Toggle(d.is_surface())),
    ])
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::SketchRevolve(d) = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Angle",
        "deg",
        d.angle().resolve(params).unwrap_or(0.0).to_degrees(),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::SketchRevolve(d) = def else {
        return Err(wire_err("edit revolve", "SketchRevolve definition"));
    };
    let deg = first_scalar_f64(req)?;
    let angle = DatumAngle::constant(deg.to_radians()).map_err(|e| wire_err("edit revolve", e))?;
    let updated = d
        .clone()
        .with_angle(angle)
        .map_err(|e| wire_err("edit revolve", e))?;
    Ok(PartFeatureDefinition::SketchRevolve(Box::new(updated)))
}
