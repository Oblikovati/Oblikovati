// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Create.Extrude` (alias `"E"`, shortcut `"Shift+E"`).

mod boolean_target;
mod direction;
pub(crate) mod distance_handle;
mod end_faces;
pub(crate) mod ends;
mod extent;
mod face_profile;
pub(crate) mod output;
mod panel;
mod terminator;
mod wire_add;

use crate::features::panel_values::{
    body_values, boolean_value, choice_value, optional_angle_value, profile_tag,
};
pub(crate) use wire_add::{default_tapers, wire_add};

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{SketchPrismDefinition, SketchPrismRecipe},
        work_geometry::{DatumAngle, DatumLength},
    },
    features::{
        body_name,
        field::{NEW_SOLID, note, picks, toggle},
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            panel_map, sel_val,
        },
        wire_helpers::{first_scalar_f64, scalar, scalar_f64_at, wire_err},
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
#[cfg(test)]
use oblikovati_sketch::DocumentSketchId;
pub(crate) use panel::panel_request;

pub(crate) const COMMAND: &str = "Create.Extrude";

const WIRE: &[WireEndpoint] = &[
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add an Extrude feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit an Extrude feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect an Extrude feature"),
];

const INPUT_FIELDS: &[FieldBlueprint] = &[FieldBlueprint::Selector {
    id: "profiles",
    label: "Profiles",
    kind: SelectorKind::Profile,
    min_count: 1,
    max_count: None,
}];

const BEHAVIOR_FIELDS: &[FieldBlueprint] = &[
    ends::START,
    ends::START_PLANE,
    ends::EXTENT,
    FieldBlueprint::Choice {
        id: "direction",
        label: "Direction",
        options: direction::DIRECTIONS,
        default_selected: "Default",
        radio: true,
    },
    FieldBlueprint::Quantity {
        id: "distance",
        label: "Distance",
        dimension: Dimension::Length,
        default_expr: output::DEFAULT_DISTANCE,
    },
    ends::END_FACE,
    ends::END_BODY,
    ends::OFFSET,
    ends::REVERSE_OFFSET,
    ends::SECOND_EXTENT,
    FieldBlueprint::PositiveQuantity {
        id: "distance2",
        label: "Distance B",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    ends::SECOND_FACE,
    ends::SECOND_BODY,
    end_faces::EXTEND_FIELD,
    end_faces::ALTERNATE_FIELD,
    end_faces::CURVED_FIELD,
    FieldBlueprint::Button {
        id: "swap_sides",
        label: "Swap Sides",
        press: ends::swap_sides,
    },
];

const OUTPUT_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Choice {
        id: "boolean",
        label: "Boolean",
        options: &["Join", "Cut", "Intersect", NEW_SOLID],
        default_selected: "Join",
        radio: true,
    },
    picks("solids", "Solids", SelectorKind::Body, 0, None),
    toggle("flip_side", "Flip Side to Cut", false),
    output::SURFACE_FIELD,
    note(body_name::FIELD, "Body Name"),
    output::PRIMITIVE_FIELD,
];

const ADVANCED_FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Quantity {
        id: "taper",
        label: "Taper A",
        dimension: Dimension::Angle,
        default_expr: "0 deg",
    },
    FieldBlueprint::Button {
        id: "reverse_taper",
        label: "Reverse Taper",
        press: direction::reverse_taper,
    },
    ends::SECOND_TAPER,
    output::MATCH_SHAPE_FIELD,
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
        label: "Extrude",
        tab: "3D Model",
        category: "Create",
        alias: "E",
        primary_word: "EXTRUDE",
        aliases: &["EXT"],
        syntax: "EXTRUDE (profile) <distance> [Join|Cut|Intersect|NewSolid]",
        prompt: "Select profile and enter extrusion distance",
        options: &["Join", "Cut", "Intersect", "NewSolid", "Symmetric"],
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
    panel_request,
    selects_result: false,
};

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::SketchPrism(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let second_taper = r.second_taper.as_ref().or(r.taper.as_ref());
    let mut values = panel_map([
        ("profiles", sel_val(shown_profiles(&r, doc))),
        ("direction", choice_value(direction::shown(&r))),
        ("taper", optional_angle_value(r.taper.as_ref(), doc)),
        ("taper2", optional_angle_value(second_taper, doc)),
    ]);
    values.extend(shown_boolean(d));
    values.extend(ends::shown(&r, doc));
    values.extend(end_faces::shown(d));
    values
}

fn shown_profiles(r: &SketchPrismRecipe, doc: &PartDocument) -> Vec<String> {
    let outputs = r.additional_outputs.iter().map(|output| &output.selection);
    let shown = |profile| {
        profile_tag(doc, r.sketch, profile)
            .or_else(|| output::open_chain_tag(doc, r.sketch, profile))
    };
    std::iter::once(&r.selection)
        .chain(outputs)
        .filter_map(shown)
        .collect()
}

fn shown_boolean(prism: &SketchPrismDefinition) -> InitialPanelValues {
    let bodies = prism.all_boolean_targets().map(|target| target.key());
    panel_map([
        // A cut of all the bodies that it touches has an operation, but no target (#4432).
        ("boolean", boolean_value(prism.boolean_operation())),
        ("solids", body_values(bodies)),
        ("flip_side", PanelValue::Toggle(prism.flip_side_to_cut())),
        (output::SURFACE, PanelValue::Toggle(prism.is_surface())),
    ])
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
    let (depth, taper) = (scalar_f64_at(req, 0), scalar_f64_at(req, 1));
    let mut prism = d.as_ref().clone();
    // An edit of only the taper keeps the depth and its expression (#4432).
    if depth.is_some() || taper.is_none() {
        prism = with_depth(d, doc.parameters(), first_scalar_f64(req)?)?;
    }
    let updated = apply_optional_taper(prism, taper)?;
    Ok(PartFeatureDefinition::SketchPrism(Box::new(updated)))
}

fn with_depth(
    prism: &SketchPrismDefinition,
    params: &ParameterSheet,
    depth: f64,
) -> Result<SketchPrismDefinition, DomainError> {
    let mut recipe = prism.recipe();
    let unit = unit_displacement(prism, params);
    recipe.displacement = unit.map(|c| DatumLength::Constant(c * depth));
    SketchPrismDefinition::from_recipe(&recipe).map_err(|e| wire_err("edit extrude", e))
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

#[cfg(test)]
mod distance_handle_tests;
#[cfg(test)]
mod end_faces_tests;
#[cfg(test)]
mod extent_tests;
#[cfg(test)]
mod face_profile_tests;
#[cfg(test)]
mod output_tests;
#[cfg(test)]
mod tests;
