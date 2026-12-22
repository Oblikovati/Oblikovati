// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Hole` (alias `"H"`, shortcut `"Shift+H"`).

mod clearance;
mod edit;
mod panel;
mod wire_add;

pub(crate) use panel::panel_request;
pub(crate) use wire_add::wire_add;

use self::edit::{apply_edit, apply_hole_seat, hole_seat_label};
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
            json_datum_length, json_name, json_opt_length_cm, origin_plane_ref,
            resolve_body_and_face, resolve_origin_or_work_plane, scalar, wire_err,
        },
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::{
    types::LARGE_ICON_BUTTON,
    wire::{FeatureScalar, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT, METHOD_FEATURES_GET},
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
    sections: panel::SECTIONS,
    primary_quantity_id: Some("diameter"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
};

fn hydrate_edit(def: &PartFeatureDefinition, params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Hole(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let diameter = r.diameter.resolve(params).unwrap_or(0.6);
    let (term, depth) = hole_termination(&r.extent, params);
    let placement = format!("face:{}", hex_key(&r.face));
    let term_surface = hole_termination_surface_tags(&r.extent);
    panel_map([
        ("placement", sel_val(vec![placement])),
        ("diameter", expr_val(diameter, "cm")),
        ("termination", PanelValue::Choice(term.into())),
        ("termination_surface", sel_val(term_surface)),
        ("depth", expr_val(depth, "cm")),
        (
            "seat",
            PanelValue::Choice(hole_seat_label(&r.options.seat).into()),
        ),
    ])
}

fn hole_termination_surface_tags(extent: &HoleExtent) -> Vec<String> {
    let HoleExtent::ToSurface(surface) = extent else {
        return Vec::new();
    };
    let tag = match surface {
        HoleTerminationSurface::OriginPlane(plane) => origin_plane_ref(*plane).into(),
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

pub(super) fn termination_surface_arg(args: Option<&Value>) -> Result<Option<&str>, DomainError> {
    let Some(v) = args else {
        return Ok(None);
    };
    non_empty_selector(v, "termination_surface")
}

pub(super) fn non_empty_selector<'a>(
    v: &'a Value,
    field: &str,
) -> Result<Option<&'a str>, DomainError> {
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
    v.get("termination_surface").is_some_and(|val| {
        val.as_array().is_some_and(Vec::is_empty)
            || val.as_str().is_some_and(|s| s.trim().is_empty())
    })
}

pub(super) fn hole_to_surface(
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

pub(super) fn resolve_planar_face_selector(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    trimmed: &str,
    field: &str,
) -> Result<(Vec<u8>, Vec<u8>), DomainError> {
    let key = decode_planar_face_token(doc, eval, trimmed, field)?;
    resolve_validated_planar_face(doc, eval, key, field, trimmed)
}

fn decode_planar_face_token(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    trimmed: &str,
    field: &str,
) -> Result<Vec<u8>, DomainError> {
    if let Some(rest) = trimmed.strip_prefix("face:") {
        return decode_wire_ref(rest, field);
    }
    if let Some((body_idx, face_idx)) = parse_body_face_pick(trimmed) {
        return resolve_body_face_key(doc, eval, body_idx, face_idx);
    }
    let expected = if field == "placement" {
        "planar B-Rep face (face:<hex>, body/<n>/face/<m>, or hex/base64 face key)"
    } else {
        "origin plane, work plane, face:<hex>, or body/<n>/face/<m>"
    };
    decode_wire_ref(trimmed, field)
        .map_err(|_| wire_err(format!("hole {field} {trimmed:?}"), expected))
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

#[cfg(test)]
mod tests;
