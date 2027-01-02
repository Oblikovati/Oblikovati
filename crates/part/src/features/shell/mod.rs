// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Shell` (alias `"SH"`).

mod panel;
mod wire_add;
use crate::features::panel_values::{choice_value, face_values, length_value};
pub(crate) use wire_add::wire_add;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        shell::{ShellDefinition, ShellDirection, ShellFaceThickness, ShellType},
        work_geometry::DatumLength,
    },
    features::{
        field::{choice, picks, size, toggle},
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map,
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
use oblikovati_command_core::{SelectorKind, WireEndpoint};
use oblikovati_foundation::{Dimension, DomainError};
use oblikovati_parameters::ParameterSheet;
pub(crate) use panel::panel_request;

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Shell feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Shell feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Shell feature"),
];

/// The form of the outer corners. The contract has no name for this argument, so the key is an
/// addition of this host.
pub(crate) const SHELL_TYPE: &str = "shellType";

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
    picks(
        "override_faces",
        "Override Faces",
        SelectorKind::Face,
        0,
        None,
    ),
    size(
        "override_thickness",
        "Override Thickness",
        Dimension::Length,
        "1 mm",
    ),
    choice("shell_type", "Shell Type", &["Sharp", "Rounded"], "Sharp"),
    toggle("allow_approximation", "Allow Approximation", false),
    choice(
        "approx_type",
        "Type",
        &["Mean", "Never too thin", "Never too thick"],
        "Mean",
    ),
    choice(
        "approx_tolerance",
        "Tolerance",
        &["Optimized", "Specified"],
        "Optimized",
    ),
    size("approx_percent", "Tolerance %", Dimension::Unitless, "10.0"),
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "behavior",
    title: "Behavior",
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
    panel_request,
    selects_result: false,
};

fn shell_direction_label(dir: ShellDirection) -> &'static str {
    match dir {
        ShellDirection::Inside => "Inside",
        ShellDirection::Outside => "Outside",
        ShellDirection::Both => "Both",
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Shell(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let corners = match r.options.shell_type {
        ShellType::Sharp => "Sharp",
        ShellType::Rounded => "Rounded",
    };
    let dir = shell_direction_label(r.direction);
    let mut values = panel_map([
        ("remove_faces", face_values(&r.openings)),
        ("thickness", length_value(&r.thickness, doc)),
        ("direction", choice_value(dir)),
        ("shell_type", choice_value(corners)),
    ]);
    values.extend(override_values(&r.face_thicknesses, doc));
    values.extend(approx_defaults());
    values
}

fn approx_defaults() -> InitialPanelValues {
    use oblikovati_command_core::PanelValue;
    panel_map([
        ("allow_approximation", PanelValue::Toggle(false)),
        ("approx_type", choice_value("Mean")),
        ("approx_tolerance", choice_value("Optimized")),
        ("approx_percent", PanelValue::Expression("10.0".into())),
    ])
}

/// The faces with their own thickness. The panel has one thickness for all of them; a shell with
/// more than one shows only the first, and then the edit refuses a change of it.
fn override_values(walls: &[ShellFaceThickness], doc: &PartDocument) -> InitialPanelValues {
    let Some(first) = walls.first() else {
        return InitialPanelValues::new();
    };
    let faces: Vec<_> = walls.iter().map(|wall| wall.face.clone()).collect();
    panel_map([
        ("override_faces", face_values(&faces)),
        ("override_thickness", length_value(&first.thickness, doc)),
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
