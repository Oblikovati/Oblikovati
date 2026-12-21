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
            ResolvedPlaneRef,
            dto::{decode_wire_ref, json_selector_str, owner_body_for_face},
            first_scalar_f64, json_datum_length, json_name, json_opt_length_cm,
            resolve_body_and_face, resolve_origin_or_work_plane, scalar, scalar_f64_at, wire_err,
        },
    },
    kernel::body_queries::hex_key,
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
    FieldBlueprint::Selector {
        id: "termination_surface",
        label: "Termination Surface",
        kind: SelectorKind::WorkPlane,
        min_count: 0,
        max_count: Some(1),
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
    let (body, face) = resolve_hole_placement(doc, eval, v)?;
    let recipe = hole_recipe(doc, eval, body, face, v)?;
    let def = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("hole", e))?;
    Ok((
        json_name(v, "Hole"),
        PartFeatureDefinition::Hole(Box::new(def)),
    ))
}

fn resolve_hole_placement(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    if v.get("faceKey").is_some_and(|f| !f.is_null()) {
        return resolve_body_and_face(doc, eval, v);
    }
    let raw = non_empty_selector(v, "placement")?.ok_or_else(|| {
        wire_err(
            format!("hole placement args={v}"),
            "placement face selector or faceKey",
        )
    })?;
    resolve_planar_face_selector(doc, eval, raw.trim(), "placement")
}

fn hole_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body: Vec<u8>,
    face: Vec<u8>,
    v: &Value,
) -> Result<HoleRecipe, DomainError> {
    let diameter = json_datum_length(doc, v, "diameter", 0.6)?;
    let extent = hole_add_extent(doc, eval, v)?;
    let mut recipe = HoleRecipe {
        version: 1,
        body,
        face,
        position: HolePosition::FaceCentroid,
        diameter,
        extent,
        options: HoleOptions::default(),
    };
    recipe.version = recipe.canonical_version();
    Ok(recipe)
}

fn hole_add_extent(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<HoleExtent, DomainError> {
    let term = v.get("termination").and_then(Value::as_str);
    match term.map(str::to_ascii_lowercase).as_deref() {
        Some("throughall") => Ok(HoleExtent::ThroughAll),
        Some("distance") => Ok(HoleExtent::Distance(DatumLength::Constant(
            json_opt_length_cm(doc, v, "depth")?.unwrap_or(1.0),
        ))),
        Some("tosurface") => hole_to_surface(doc, eval, Some(v), &HoleExtent::ThroughAll),
        Some(other) => Err(wire_err(
            format!("hole termination {other:?}"),
            "ThroughAll, Distance, or ToSurface",
        )),
        None => hole_default_add_extent(doc, eval, v),
    }
}

fn hole_default_add_extent(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<HoleExtent, DomainError> {
    if termination_surface_arg(Some(v))?.is_some() {
        return hole_to_surface(doc, eval, Some(v), &HoleExtent::ThroughAll);
    }
    match json_opt_length_cm(doc, v, "depth")? {
        Some(d) => Ok(HoleExtent::Distance(DatumLength::Constant(d))),
        None => Ok(HoleExtent::ThroughAll),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Hole(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let diameter = r.diameter.resolve(params).unwrap_or(0.6);
    let (term, depth) = hole_termination(&r.extent, params);
    let placement = format!("face:body:{}", d.body_source().0);
    let term_surface = hole_termination_surface_tags(&r.extent);
    panel_map([
        ("placement", sel_val(vec![placement])),
        ("diameter", expr_val(diameter, "cm")),
        ("termination", PanelValue::Choice(term.into())),
        ("termination_surface", sel_val(term_surface)),
        ("depth", expr_val(depth, "cm")),
    ])
}

fn hole_termination_surface_tags(extent: &HoleExtent) -> Vec<String> {
    let HoleExtent::ToSurface(surface) = extent else {
        return Vec::new();
    };
    let tag = match surface {
        HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xy) => "origin/plane/xy".into(),
        HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xz) => "origin/plane/xz".into(),
        HoleTerminationSurface::OriginPlane(HoleOriginPlane::Yz) => "origin/plane/yz".into(),
        HoleTerminationSurface::WorkPlane(id) => format!("plane/{}", id.0),
        HoleTerminationSurface::Face(key) => format!("face:{}", hex_key(key)),
    };
    vec![tag]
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
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Hole(d) = def else {
        return Err(wire_err("edit hole", "Hole definition"));
    };
    let mut recipe = d.recipe();
    recipe.diameter = DatumLength::Constant(first_scalar_f64(req)?);
    apply_hole_extent(doc, eval, &mut recipe, req)?;
    recipe.version = recipe.canonical_version();
    let updated = HoleDefinition::from_recipe(recipe).map_err(|e| wire_err("edit hole", e))?;
    Ok(PartFeatureDefinition::Hole(Box::new(updated)))
}

fn apply_hole_extent(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut HoleRecipe,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let args = req.args.0.as_ref();
    let term = args
        .and_then(|v| v.get("termination"))
        .and_then(Value::as_str);
    let depth = scalar_f64_at(req, 1);
    if term == Some("ThroughAll") {
        recipe.extent = HoleExtent::ThroughAll;
    } else if term == Some("Distance")
        || (term.is_none() && matches!(recipe.extent, HoleExtent::Distance(_)) && depth.is_some())
    {
        recipe.extent = HoleExtent::Distance(DatumLength::Constant(depth.unwrap_or(1.0)));
    } else if term == Some("ToSurface")
        || (term.is_none() && termination_surface_arg(args)?.is_some())
    {
        recipe.extent = hole_to_surface(doc, eval, args, &recipe.extent)?;
    }
    Ok(())
}

fn termination_surface_arg(args: Option<&Value>) -> Result<Option<&str>, DomainError> {
    let Some(v) = args else {
        return Ok(None);
    };
    if let Some(raw) = non_empty_selector(v, "termination_surface")? {
        return Ok(Some(raw));
    }
    non_empty_selector(v, "terminationPlane")
}

fn non_empty_selector<'a>(v: &'a Value, field: &str) -> Result<Option<&'a str>, DomainError> {
    if v.get(field)
        .and_then(Value::as_array)
        .is_some_and(Vec::is_empty)
    {
        return Ok(None);
    }
    Ok(json_selector_str(v, field)?.filter(|s| !s.trim().is_empty()))
}

fn has_explicit_empty_surface(args: Option<&Value>) -> bool {
    let Some(v) = args else {
        return false;
    };
    ["termination_surface", "terminationPlane"].iter().any(|k| {
        let Some(val) = v.get(*k) else {
            return false;
        };
        val.as_array().is_some_and(Vec::is_empty)
            || val.as_str().is_some_and(|s| s.trim().is_empty())
    })
}

fn hole_to_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: Option<&Value>,
    current: &HoleExtent,
) -> Result<HoleExtent, DomainError> {
    if let Some(raw) = termination_surface_arg(args)? {
        let surface = resolve_hole_termination_surface(doc, eval, raw)?;
        return Ok(HoleExtent::ToSurface(surface));
    }
    if !has_explicit_empty_surface(args) && matches!(current, HoleExtent::ToSurface(_)) {
        return Ok(current.clone());
    }
    Err(wire_err(
        format!("hole termination_surface args={args:?}"),
        "origin plane, work plane, or planar B-Rep face when termination is ToSurface",
    ))
}

fn resolve_hole_termination_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &str,
) -> Result<HoleTerminationSurface, DomainError> {
    let trimmed = raw.trim();
    if let Ok(resolved) = resolve_origin_or_work_plane(doc, trimmed, "hole termination_surface") {
        return Ok(match resolved {
            ResolvedPlaneRef::Origin(plane) => HoleTerminationSurface::OriginPlane(plane),
            ResolvedPlaneRef::WorkPlane(id) => HoleTerminationSurface::WorkPlane(id),
        });
    }
    let (_, face) = resolve_planar_face_selector(doc, eval, trimmed, "termination_surface")?;
    Ok(HoleTerminationSurface::Face(face))
}

fn resolve_planar_face_selector(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    trimmed: &str,
    field: &str,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    if let Some(rest) = trimmed.strip_prefix("face:") {
        let key = decode_wire_ref(rest, field)?;
        return resolve_validated_planar_face(doc, eval, key, field, trimmed);
    }
    if let Some((body_idx, face_idx)) = parse_body_face_pick(trimmed) {
        let key = resolve_body_face_key(doc, eval, body_idx, face_idx)?;
        return resolve_validated_planar_face(doc, eval, key, field, trimmed);
    }
    let key = decode_wire_ref(trimmed, field).map_err(|_| {
        wire_err(
            format!("hole {field} {trimmed:?}"),
            "origin plane, work plane, face:<hex>, or body/<n>/face/<m>",
        )
    })?;
    resolve_validated_planar_face(doc, eval, key, field, trimmed)
}

fn resolve_validated_planar_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    face_key: Vec<u8>,
    field: &str,
    raw: &str,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    let ev = eval.evaluate(doc)?;
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let body_key = owner_body_for_face(&ev, &face_key, field)?;
    let planar = ev
        .evaluation()
        .ordered_bodies()
        .any(|b| b.face_plane(scope, guid, &face_key).is_ok());
    if !planar {
        return Err(wire_err(
            format!("hole {field} {raw:?}"),
            "planar B-Rep face belonging to an evaluated body",
        ));
    }
    Ok((body_key, face_key))
}

fn parse_body_face_pick(raw: &str) -> Option<(usize, usize)> {
    let rest = raw.strip_prefix("body/")?;
    let (body_s, face_s) = rest.split_once("/face/")?;
    let body_idx = body_s.parse::<usize>().ok()?;
    let face_idx = face_s.parse::<usize>().ok()?;
    Some((body_idx, face_idx))
}

fn resolve_body_face_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_idx: usize,
    face_idx: usize,
) -> Result<Vec<u8>, DomainError> {
    let ev = eval.evaluate(doc)?;
    let (_, body) = ev
        .evaluation()
        .ordered_body_slots()
        .nth(body_idx)
        .ok_or_else(|| wire_err(format!("body/{body_idx}"), "existing body index"))?;
    let keys = body
        .face_reference_keys(ev.scope(), ev.document_guid())
        .map_err(|e| wire_err("termination_surface", e))?;
    keys.into_iter().nth(face_idx).ok_or_else(|| {
        wire_err(
            format!("body/{body_idx}/face/{face_idx}"),
            "existing face index",
        )
    })
}
