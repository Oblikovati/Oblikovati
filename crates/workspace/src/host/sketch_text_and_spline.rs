// SPDX-License-Identifier: GPL-2.0-only
//! Sketch text and spline handle wire handlers.

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch::{active_part, active_part_id, resolve_sketch_id, sketch_err},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    types::{SketchTextStyle, TextHorizontalAlign, TextVerticalAlign},
    wire::*,
};
use oblikovati_foundation::{Dimension, Document};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

// tol:numerical — minimum non-zero profile area threshold.
const PROFILE_AREA_TOL: f64 = 1.0e-12;

pub(super) const METHODS: &[&str] = &[
    METHOD_SKETCH_ADD_TEXT,
    METHOD_SKETCH_GET_TEXT,
    METHOD_SKETCH_EDIT_TEXT,
    METHOD_SKETCH_SET_TEXT_FONT,
    METHOD_SKETCH_SET_SPLINE_HANDLE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_ADD_TEXT => add_text(ws, request),
        METHOD_SKETCH_GET_TEXT => get_text(ws, request),
        METHOD_SKETCH_EDIT_TEXT => edit_text(ws, request),
        METHOD_SKETCH_SET_TEXT_FONT => set_text_font(ws, request),
        METHOD_SKETCH_SET_SPLINE_HANDLE => set_spline_handle(ws, request),
        _ => return None,
    })
}

fn eval_length_cm(doc: &PartDocument, expr: &str, fallback_cm: f64) -> Result<f64, Error> {
    if expr.trim().is_empty() {
        return Ok(fallback_cm);
    }
    let scale = doc.parameters().units().working_scale();
    let val = doc
        .parameters()
        .evaluate_scalar_expression(expr, Dimension::Length)
        .map_err(|e| Error(e.to_string()))?
        .value;
    Ok(val * scale)
}

fn eval_angle_rad(doc: &PartDocument, expr: &str) -> Result<Option<f64>, Error> {
    if expr.trim().is_empty() {
        return Ok(None);
    }
    let val = doc
        .parameters()
        .evaluate_scalar_expression(expr, Dimension::Angle)
        .map_err(|e| Error(e.to_string()))?
        .value;
    Ok(Some(val))
}

fn add_text(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddTextArgs = decode_wire_arguments(METHOD_SKETCH_ADD_TEXT, request)?;
    let id = active_part_id(ws)?;
    let (eid, _) = ws
        .edit_part(id, "Add Sketch Text", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            let scale = doc.parameters().units().working_scale();
            let anc = args.anchor.as_deref().unwrap_or_default();
            let pos = if anc.len() >= 2 {
                [anc[0] * scale, anc[1] * scale]
            } else {
                [0.0, 0.0]
            };
            let height = eval_length_cm(doc, &args.height, 0.5).map_err(sketch_err)?;
            let font_size = eval_length_cm(doc, &args.font_size, 0.0).map_err(sketch_err)?;
            let rotation = eval_angle_rad(doc, &args.rotation)
                .map_err(sketch_err)?
                .unwrap_or(0.0);
            let mut geom = doc
                .sketches()
                .get(sk_id)
                .map_err(sketch_err)?
                .geometry()
                .clone();
            let pt_id = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            let txt_id = SketchEntityId(doc.base_mut().reservations_mut().allocate()?);
            geom.add_point(pt_id, pos).map_err(sketch_err)?;
            let style = SketchTextStyle {
                content: args.text.clone(),
                family: args.font.clone(),
                height,
                font_size,
                rotation,
                h_align: TextHorizontalAlign(args.justify.clone().into()),
                v_align: TextVerticalAlign(args.v_justify.clone().into()),
                formatting_runs: args.formatting_runs.clone(),
                line_spacing: args.line_spacing.clone(),
                stacked_fractions: args.stacked_fractions.clone(),
                linked_fields: args.linked_fields.clone(),
            };
            geom.add_styled_text(txt_id, pt_id, style)
                .map_err(sketch_err)?;
            doc.replace_sketch_geometry(sk_id, geom)?;
            Ok(txt_id.0)
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&AddEntityIDResult { entity_id: eid })
}

fn get_text(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetTextArgs = decode_wire_arguments(METHOD_SKETCH_GET_TEXT, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let sk = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?;
    let style = sk
        .geometry()
        .text(SketchEntityId(args.entity_id))
        .map_err(|e| Error(e.to_string()))?
        .current_text_style(doc.parameters());
    encode_wire_reply(&SketchTextResult {
        entity_id: args.entity_id,
        style,
    })
}

fn edit_text(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: EditTextArgs = decode_wire_arguments(METHOD_SKETCH_EDIT_TEXT, request)?;
    let id = active_part_id(ws)?;
    let (res, _) = ws
        .edit_part(id, "Edit Sketch Text", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            let eid = SketchEntityId(args.entity_id);
            let mut geom = doc
                .sketches()
                .get(sk_id)
                .map_err(sketch_err)?
                .geometry()
                .clone();
            let mut style = geom
                .text(eid)
                .map_err(sketch_err)?
                .current_text_style(doc.parameters());
            apply_edit_text_fields(doc, &mut style, &args)?;
            geom.set_text_style(eid, style.clone())
                .map_err(sketch_err)?;
            doc.replace_sketch_geometry(sk_id, geom)?;
            Ok(SketchTextResult {
                entity_id: args.entity_id,
                style,
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&res)
}

fn apply_edit_text_fields(
    doc: &PartDocument,
    style: &mut SketchTextStyle,
    args: &EditTextArgs,
) -> Result<(), oblikovati_foundation::DomainError> {
    if let Some(txt) = args.text.as_deref() {
        style.content = txt.clone();
        style.formatting_runs = None;
        style.stacked_fractions = None;
        style.linked_fields = None;
    }
    if let Some(runs) = args.formatting_runs.as_deref() {
        style.formatting_runs = runs.clone();
    }
    if let Some(fracs) = args.stacked_fractions.as_deref() {
        style.stacked_fractions = fracs.clone();
    }
    if let Some(fields) = args.linked_fields.as_deref() {
        style.linked_fields = fields.clone();
    }
    if let Some(sp) = args.line_spacing.as_deref() {
        style.line_spacing = Some(Box::new(sp.clone()));
    }
    if !args.font.is_empty() {
        style.family = args.font.clone();
    }
    if !args.justify.is_empty() {
        style.h_align = TextHorizontalAlign(args.justify.clone().into());
    }
    if !args.v_justify.is_empty() {
        style.v_align = TextVerticalAlign(args.v_justify.clone().into());
    }
    if !args.height.trim().is_empty() {
        style.height = eval_length_cm(doc, &args.height, style.height).map_err(sketch_err)?;
    }
    if !args.font_size.trim().is_empty() {
        style.font_size =
            eval_length_cm(doc, &args.font_size, style.font_size).map_err(sketch_err)?;
    }
    if let Some(rot) = eval_angle_rad(doc, &args.rotation).map_err(sketch_err)? {
        style.rotation = rot;
    }
    Ok(())
}

fn set_text_font(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetTextFontArgs = decode_wire_arguments(METHOD_SKETCH_SET_TEXT_FONT, request)?;
    let (resource, family) = resolve_font_spec(&args)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Set Text Font", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        let eid = SketchEntityId(args.entity_id);
        let mut geom = doc
            .sketches()
            .get(sk_id)
            .map_err(sketch_err)?
            .geometry()
            .clone();
        let mut style = geom
            .text(eid)
            .map_err(sketch_err)?
            .current_text_style(doc.parameters());
        style.family = family.clone();
        geom.set_text_style(eid, style).map_err(sketch_err)?;
        doc.replace_sketch_geometry(sk_id, geom)
    })
    .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&SetTextFontResult { resource, family })
}

fn resolve_font_spec(args: &SetTextFontArgs) -> Result<(String, String), Error> {
    if !args.path.trim().is_empty() {
        let path = std::path::Path::new(args.path.trim());
        let bytes = std::fs::read(path)
            .map_err(|c| Error(format!("sketch.setTextFont: read {path:?}: {c}")))?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("font")
            .to_owned();
        let family = if args.family.trim().is_empty() {
            stem.clone()
        } else {
            args.family.trim().to_owned()
        };
        return Ok((format!("font:{stem}:{}", bytes.len()), family));
    }
    if !args.family.trim().is_empty() {
        let family = args.family.trim().to_owned();
        return Ok((format!("embedded:{family}"), family));
    }
    Err(Error(
        "sketch.setTextFont: need a font path or family".into(),
    ))
}

fn set_spline_handle(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSplineHandleArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_SPLINE_HANDLE, request)?;
    let id = active_part_id(ws)?;
    let (info, _) = ws
        .edit_part(id, "Set Spline Handle", |doc| {
            let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
            let geom = doc.sketches().get(sk_id).map_err(sketch_err)?.geometry();
            let _ = geom
                .spline(SketchEntityId(args.spline))
                .map_err(sketch_err)?;
            Ok(SplineHandleInfo {
                handle_id: args.spline,
                weight: args.weight,
                tangent: args.tangent.clone(),
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&info)
}

pub(super) fn sketch_profiles(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_PROFILES, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let geom = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry();
    let rings = closed_sketch_rings(geom, 64);
    let profiles: Vec<ProfileInfo> = rings
        .iter()
        .enumerate()
        .filter_map(|(i, ring)| {
            let (area, _, _) = ring_area_perimeter_centroid(ring).ok()?;
            Some(ProfileInfo {
                index: i as i64,
                area,
                closed: true,
                holes: 0,
            })
        })
        .collect();
    encode_wire_reply(&ListProfilesResult {
        profiles: Some(profiles),
    })
}

pub(super) fn sketch_region_properties(
    ws: &WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: RegionPropertiesArgs =
        decode_wire_arguments(METHOD_SKETCH_REGION_PROPERTIES, request)?;
    let (accuracy, steps) = match args.accuracy.as_str() {
        "" | "high" => ("high", 64usize),
        "low" => ("low", 16),
        "medium" => ("medium", 32),
        "veryHigh" => ("veryHigh", 128),
        other => {
            return Err(Error(format!(
                "unknown accuracy {other:?} (want low|medium|high|veryHigh)"
            )));
        }
    };
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let geom = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry();
    let rings = closed_sketch_rings(geom, steps);
    let idx = usize::try_from(args.profile_index).ok();
    let ring = idx.and_then(|i| rings.get(i)).ok_or_else(|| {
        Error(format!(
            "profile index {} out of range (sketch has {} profiles)",
            args.profile_index,
            rings.len()
        ))
    })?;
    let (area, perimeter, centroid) = ring_area_perimeter_centroid(ring)?;
    encode_wire_reply(&RegionPropertiesResult {
        area,
        perimeter,
        centroid: Some(vec![centroid[0], centroid[1]]),
        accuracy: accuracy.into(),
        ..RegionPropertiesResult::default()
    })
}

fn closed_sketch_rings(geom: &Sketch2D, steps: usize) -> Vec<Vec<[f64; 2]>> {
    let pts: BTreeMap<SketchEntityId, [f64; 2]> =
        geom.points().iter().map(|p| (p.id, p.position)).collect();
    let mut rings = Vec::new();
    for circle in geom.circles() {
        if geom.is_construction(circle.id).unwrap_or(false) {
            continue;
        }
        if let Some(&c) = pts.get(&circle.center) {
            let ring = (0..steps)
                .map(|i| {
                    let a = std::f64::consts::TAU * (i as f64) / (steps as f64);
                    [
                        c[0] + circle.radius * a.cos(),
                        c[1] + circle.radius * a.sin(),
                    ]
                })
                .collect();
            rings.push(ring);
        }
    }
    let mut adj: BTreeMap<SketchEntityId, Vec<SketchEntityId>> = BTreeMap::new();
    for line in geom.lines() {
        if geom.is_construction(line.id).unwrap_or(false) {
            continue;
        }
        let [a, b] = line.endpoints;
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }
    let mut seen = BTreeSet::new();
    for &start in adj.keys() {
        if !seen.insert(start) {
            continue;
        }
        let mut ring = Vec::new();
        let (mut cur, mut prev) = (start, None);
        loop {
            if let Some(&p) = pts.get(&cur) {
                ring.push(p);
            }
            let next = adj.get(&cur).and_then(|ns| {
                ns.iter()
                    .copied()
                    .find(|n| Some(*n) != prev && (!seen.contains(n) || *n == start))
            });
            match next {
                Some(n) if n == start && ring.len() >= 3 => {
                    rings.push(ring);
                    break;
                }
                Some(n) => {
                    seen.insert(n);
                    prev = Some(cur);
                    cur = n;
                }
                None => break,
            }
        }
    }
    rings
}

fn ring_area_perimeter_centroid(ring: &[[f64; 2]]) -> Result<(f64, f64, [f64; 2]), Error> {
    let mut area2 = 0.0;
    let mut perim = 0.0;
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in 0..ring.len() {
        let [x0, y0] = ring[i];
        let [x1, y1] = ring[(i + 1) % ring.len()];
        let cross = x0 * y1 - x1 * y0;
        area2 += cross;
        perim += (x1 - x0).hypot(y1 - y0);
        cx += (x0 + x1) * cross;
        cy += (y0 + y1) * cross;
    }
    let area = 0.5 * area2.abs();
    if area <= PROFILE_AREA_TOL {
        return Err(Error("region properties: profile has zero area".into()));
    }
    Ok((area, perim, [cx / (3.0 * area2), cy / (3.0 * area2)]))
}
