// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Shell` (alias `"SH"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        shell::{ShellDefinition, ShellDirection},
        work_geometry::DatumLength,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            first_scalar_f64, json_length_cm, json_name, resolve_body_and_face, scalar, wire_err,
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Shell feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Shell feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Shell feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "remove_faces",
        label: "Remove Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
        id: "thickness",
        label: "Thickness",
        dimension: Dimension::Length,
        default_expr: "2 mm",
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Inside", "Outside", "Both"],
        default_selected: "Inside",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "shell",
    title: "Shell",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Shell",
        label: "Shell",
        tab: "3D Model",
        category: "Modify",
        alias: "SH",
        primary_word: "SHELL",
        aliases: &[],
        syntax: "SHELL (faces) <thickness> [Inside|Outside|Both]",
        prompt: "Select faces to remove and enter wall thickness",
        options: &["Inside", "Outside", "Both"],
        default_chord: None,
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("thickness"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (body, face) = resolve_body_and_face(doc, eval, v)?;
    let thickness = json_length_cm(doc, v, "thickness", 0.2)?;
    let def = PartFeatureDefinition::shell_open_faces(body, vec![face], thickness)?;
    Ok((json_name(v, "Shell"), def))
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Shell(d) = def else {
        return InitialPanelValues::new();
    };
    let thickness = d.resolved_thickness(params).unwrap_or(0.2);
    let dir = match d.recipe().direction {
        ShellDirection::Inside => "Inside",
        ShellDirection::Outside => "Outside",
        ShellDirection::Both => "Both",
    };
    let faces = (0..d.openings().len().max(1))
        .map(|i| format!("face:{i}"))
        .collect();
    panel_map([
        ("remove_faces", sel_val(faces)),
        ("thickness", expr_val(thickness, "cm")),
        ("direction", PanelValue::Choice(dir.into())),
    ])
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Shell(d) = def else {
        return Vec::new();
    };
    vec![scalar(
        0,
        "Thickness",
        "cm",
        d.resolved_thickness(params).unwrap_or(0.0),
    )]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Shell(d) = def else {
        return Err(wire_err("edit shell", "Shell definition"));
    };
    let mut recipe = d.recipe();
    recipe.thickness = DatumLength::Constant(first_scalar_f64(req)?);
    let updated = ShellDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit shell", e))?;
    Ok(PartFeatureDefinition::Shell(Box::new(updated)))
}
