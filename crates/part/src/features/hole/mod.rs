// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Hole` (alias `"H"`, shortcut `"Shift+H"`).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        hole::{
            HoleDefinition, HoleExtent, HoleOptions, HoleOriginPlane, HolePosition, HoleRecipe,
            HoleTerminationSurface,
        },
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        spec::{
            FieldBlueprint, InitialPanelValues, PartSliceMeta, PartSliceSpec, SectionBlueprint,
            expr_val, panel_map, sel_val,
        },
        wire_helpers::{
            first_scalar_f64, json_datum_length, json_name, json_opt_length_cm,
            resolve_body_and_face, scalar, scalar_f64_at, wire_err,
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
    WireEndpoint::host_command(METHOD_FEATURES_ADD, "Add a Hole feature"),
    WireEndpoint::host_command(METHOD_FEATURES_EDIT, "Edit a Hole feature"),
    WireEndpoint::host_query(METHOD_FEATURES_GET, "Inspect a Hole feature"),
];

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "placement",
        label: "Placement Face",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::PositiveQuantity {
        id: "diameter",
        label: "Diameter",
        dimension: Dimension::Length,
        default_expr: "6 mm",
    },
    FieldBlueprint::Choice {
        id: "termination",
        label: "Termination",
        options: &["ThroughAll", "Distance", "ToSurface"],
        default_selected: "ThroughAll",
        radio: false,
    },
    FieldBlueprint::PositiveQuantity {
        id: "depth",
        label: "Depth",
        dimension: Dimension::Length,
        default_expr: "10 mm",
    },
    FieldBlueprint::Choice {
        id: "seat",
        label: "Seat",
        options: &["None", "Counterbore", "Countersink", "Spotface"],
        default_selected: "None",
        radio: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "hole",
    title: "Hole Geometry",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = PartSliceSpec {
    meta: PartSliceMeta {
        command_id: "Modify.Hole",
        label: "Hole",
        tab: "3D Model",
        category: "Modify",
        alias: "H",
        primary_word: "HOLE",
        aliases: &[],
        syntax: "HOLE (face) <diameter> [ThroughAll|Distance|ToSurface]",
        prompt: "Select placement face and enter hole diameter",
        options: &["ThroughAll", "Distance", "ToSurface"],
        default_chord: Some("Shift+H"),
        button_style: LARGE_ICON_BUTTON,
        min_picks: 1,
        supports_dim_input: true,
        wire_endpoints: WIRE,
    },
    sections: SECTIONS,
    primary_quantity_id: Some("diameter"),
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
    let recipe = hole_recipe(doc, body, face, v)?;
    let def = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("hole", e))?;
    Ok((
        json_name(v, "Hole"),
        PartFeatureDefinition::Hole(Box::new(def)),
    ))
}

fn hole_recipe(
    doc: &PartDocument,
    body: Vec<u8>,
    face: Vec<u8>,
    v: &Value,
) -> Result<HoleRecipe, DomainError> {
    let diameter = json_datum_length(doc, v, "diameter", 0.6)?;
    let extent = match json_opt_length_cm(doc, v, "depth")? {
        Some(d) => HoleExtent::Distance(DatumLength::Constant(d)),
        None => HoleExtent::ThroughAll,
    };
    Ok(HoleRecipe {
        version: 1,
        body,
        face,
        position: HolePosition::FaceCentroid,
        diameter,
        extent,
        options: HoleOptions::default(),
    })
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Hole(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let diameter = r.diameter.resolve(params).unwrap_or(0.6);
    let (term, depth) = hole_termination(&r.extent, params);
    let placement = format!("face:body:{}", d.body_source().0);
    panel_map([
        ("placement", sel_val(vec![placement])),
        ("diameter", expr_val(diameter, "cm")),
        ("termination", PanelValue::Choice(term.into())),
        ("depth", expr_val(depth, "cm")),
    ])
}

fn hole_termination(extent: &HoleExtent, params: &ParameterSheet) -> (&'static str, f64) {
    match extent {
        HoleExtent::ThroughAll => ("ThroughAll", 1.0),
        HoleExtent::Distance(len) => ("Distance", len.resolve(params).unwrap_or(1.0)),
        HoleExtent::ToSurface(_) => ("ToSurface", 1.0),
    }
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Hole(d) = def else {
        return Vec::new();
    };
    let r = d.recipe();
    let dia = r.diameter.resolve(params).unwrap_or(0.0);
    let mut out = vec![scalar(0, "Diameter", "cm", dia)];
    if let HoleExtent::Distance(depth) = r.extent {
        let len = depth.resolve(params).unwrap_or(0.0);
        out.push(scalar(1, "Depth", "cm", len));
    }
    out
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Hole(d) = def else {
        return Err(wire_err("edit hole", "Hole definition"));
    };
    let mut recipe = d.recipe();
    recipe.diameter = DatumLength::Constant(first_scalar_f64(req)?);
    apply_hole_extent(&mut recipe, req);
    recipe.version = recipe.canonical_version();
    let updated = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("edit hole", e))?;
    Ok(PartFeatureDefinition::Hole(Box::new(updated)))
}

fn apply_hole_extent(recipe: &mut HoleRecipe, req: &EditFeatureArgs) {
    let args = req.args.0.as_ref();
    let term = args
        .and_then(|v| v.get("termination"))
        .and_then(Value::as_str);
    let depth = scalar_f64_at(req, 1);
    match term {
        Some("ThroughAll") => recipe.extent = HoleExtent::ThroughAll,
        Some("Distance") => {
            recipe.extent = HoleExtent::Distance(DatumLength::Constant(depth.unwrap_or(1.0)));
        }
        Some("ToSurface") => recipe.extent = hole_to_surface(args, &recipe.extent),
        _ if matches!(recipe.extent, HoleExtent::Distance(_)) && depth.is_some() => {
            recipe.extent = HoleExtent::Distance(DatumLength::Constant(depth.unwrap_or(1.0)));
        }
        _ => {}
    }
}

fn hole_to_surface(args: Option<&Value>, current: &HoleExtent) -> HoleExtent {
    if let Some(plane) = args
        .and_then(|v| v.get("terminationPlane"))
        .and_then(Value::as_str)
        .and_then(HoleOriginPlane::from_label)
    {
        return HoleExtent::ToSurface(HoleTerminationSurface::OriginPlane(plane));
    }
    if matches!(current, HoleExtent::ToSurface(_)) {
        return current.clone();
    }
    HoleExtent::ToSurface(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xy))
}
