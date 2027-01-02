// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Revolve` (alias `"R"`, shortcut `"Shift+R"`).

use crate::features::panel_values::{angle_value, boolean_value, choice_value, profile_tag};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{part::PartFeatureDefinition, work_geometry::DatumAngle},
    features::{
        body_name,
        field::{NEW_SOLID, choice, note, quantity},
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

pub(crate) const COMMAND: &str = "Create.Revolve";
/// The direction with one angle for each side of the sketch.
pub(crate) const ASYMMETRIC: &str = "Asymmetric";
const FULL_TURN: &str = "360 deg";

/// A full turn has no sides, thus it also sets the first direction again.
fn set_full_turn(values: &mut InitialPanelValues) {
    values.insert("angle".into(), PanelValue::Expression(FULL_TURN.into()));
    values.insert("direction".into(), PanelValue::Choice("Default".into()));
}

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
    FieldBlueprint::Choice {
        id: "extent",
        label: "Extent",
        options: &["Angle", "To"],
        default_selected: "Angle",
        radio: true,
    },
    choice("from", "From", &["Sketch Plane"], "Sketch Plane"),
    FieldBlueprint::Selector {
        id: "to_face",
        label: "To Face",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: &["Default", "Flipped", "Symmetric", ASYMMETRIC],
        default_selected: "Default",
        radio: true,
    },
    quantity("angle", "Angle A", Dimension::Angle, FULL_TURN),
    FieldBlueprint::Button {
        id: "full",
        label: "Full Turn",
        press: set_full_turn,
    },
    quantity("angle2", "Angle B", Dimension::Angle, "45 deg"),
];

const OUTPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["Join", "Cut", "Intersect", NEW_SOLID],
        default_selected: NEW_SOLID,
        radio: true,
    },
    note(body_name::FIELD, "Body Name"),
];

const ADVANCED_FIELDS: &[FieldBlueprint] = &[FieldBlueprint::Toggle {
    id: "surface",
    label: "Surface Output",
    default_checked: false,
}];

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
    SectionBlueprint {
        id: "output",
        title: "Output",
        collapsed: false,
        fields: OUTPUT_FIELDS,
    },
    SectionBlueprint {
        id: "advanced",
        title: "Advanced Properties",
        collapsed: false,
        fields: ADVANCED_FIELDS,
    },
];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: COMMAND,
        label: "Revolve",
        tab: "3D Model",
        category: "Create",
        alias: "R",
        primary_word: "REVOLVE",
        aliases: &["REV"],
        syntax: "REVOLVE (profile) (axis) <angle> [Full|Join|Cut|Surface]",
        prompt: "Select profile, axis, and revolution angle",
        options: &["NewSolid", "Join", "Cut", "Intersect"],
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
    selects_result: false,
};

fn revolve_angles(
    r: &crate::feature::sketch_revolve::SketchRevolveRecipe,
    doc: &PartDocument,
) -> (PanelValue, PanelValue) {
    let angle = if r.full {
        expr_val(360.0, "deg")
    } else {
        angle_value(&r.angle, doc)
    };
    let second = r
        .second_angle
        .as_ref()
        .map_or_else(|| expr_val(45.0, "deg"), |a| angle_value(a, doc));
    (angle, second)
}

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchRevolve(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let (profile, axis) = revolve_selection_tags(&r, doc);
    let (angle, second) = revolve_angles(&r, doc);
    let op = r.boolean_target.as_ref().map(|target| target.operation);
    panel_map([
        ("profile", sel_val(profile)),
        ("axis", sel_val(axis)),
        ("extent", choice_value("Angle")),
        ("direction", choice_value(panel::shown_direction(&r))),
        ("angle", angle),
        ("angle2", second),
        ("boolean", boolean_value(op)),
        ("surface", PanelValue::Toggle(r.surface)),
    ])
}

fn revolve_selection_tags(
    r: &crate::feature::sketch_revolve::SketchRevolveRecipe,
    doc: &PartDocument,
) -> (Vec<String>, Vec<String>) {
    let profile = profile_tag(doc, r.sketch, &r.selection)
        .into_iter()
        .collect();
    let axis = r
        .axis
        .or_else(|| sketch_centerline_id(doc, r.sketch))
        .map(|l| format!("sketch:{}/entity/{}", r.sketch.0, l.0))
        .into_iter()
        .collect();
    (profile, axis)
}

fn sketch_centerline_id(
    doc: &PartDocument,
    sketch: oblikovati_sketch::DocumentSketchId,
) -> Option<crate::sketch::SketchEntityId> {
    let item = doc.sketches().get(sketch).ok()?;
    item.geometry()
        .centerline_axis()
        .ok()
        .flatten()
        .map(|l| l.id)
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
