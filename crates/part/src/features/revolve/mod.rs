// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Revolve` (alias `"R"`, shortcut `"Shift+R"`).

use crate::features::panel_values::{angle_value, boolean_value, profile_tag};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{part::PartFeatureDefinition, work_geometry::DatumAngle},
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{first_scalar_f64, scalar, wire_err},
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

mod panel;
mod wire_add;
pub(crate) use panel::panel_request;
pub(crate) use wire_add::wire_add;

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
    panel_request,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchRevolve(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let profile = profile_tag(doc, r.sketch, &r.selection);
    let axis = r
        .axis
        .map(|line| format!("sketch:{}/entity/{}", r.sketch.0, line.0));
    let angle = match r.full {
        true => expr_val(360.0, "deg"),
        false => angle_value(&r.angle, doc),
    };
    let operation = r.boolean_target.as_ref().map(|target| target.operation);
    panel_map([
        ("profile", sel_val(profile.into_iter().collect())),
        ("axis", sel_val(axis.into_iter().collect())),
        ("angle", angle),
        ("boolean", boolean_value(operation)),
        ("surface", PanelValue::Toggle(r.surface)),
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
