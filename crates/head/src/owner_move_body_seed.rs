// SPDX-License-Identifier: GPL-2.0-only
//! Edit-seed hydration, v2 metadata conversion, and 3D axis/arrow overlays for Move Bodies (#3918).
use oblikovati_gui::{
    GuiMoveBodyAxisRef, GuiMoveBodyEditSeed, GuiMoveBodyEntry, GuiMoveBodyEntryKind,
    GuiMoveBodyEntryOverlay,
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        FeatureId,
        move_body::{MoveBodyDefinition, MoveBodyOperation, MoveBodyOperationMeta},
        part::{PartFeatureDefinition, PartFeatureEvaluation},
        work_axis::WorkAxisLine,
        work_geometry::{DatumAngle, DatumLength, WorkGeometryEvaluation},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumAxis;
use std::collections::BTreeMap;

/// Active 3D direction/rotation axis overlay for the Move Bodies preview.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::owner) struct MoveBodyAxisOverlay {
    pub(in crate::owner) document: u64,
    pub(in crate::owner) kind: GuiMoveBodyEntryKind,
    pub(in crate::owner) origin: [f64; 3],
    pub(in crate::owner) direction: [f64; 3],
    pub(in crate::owner) reversed: bool,
}

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiMoveBodyEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::MoveBody(definition) = feature.definition() else {
            continue;
        };
        let body_hex = encode_hex(definition.body());
        let body_index = evaluation
            .and_then(|eval| {
                eval.ordered_bodies().enumerate().find_map(|(idx, body)| {
                    body.body_reference_key(history, guid)
                        .ok()
                        .filter(|key| *key == definition.body())
                        .and_then(|_| i64::try_from(idx).ok())
                })
            })
            .unwrap_or(0);
        let entries = definition_to_entries(snapshot, definition);
        seeds.insert(
            feature.id(),
            GuiMoveBodyEditSeed {
                generation: 0,
                body_key: body_hex,
                body_index,
                entries,
            },
        );
    }
    seeds
}

pub(super) fn metadata_from_overlays(
    overlays: &[GuiMoveBodyEntryOverlay],
) -> Vec<MoveBodyOperationMeta> {
    overlays
        .iter()
        .map(|overlay| MoveBodyOperationMeta {
            axis_label: overlay.axis.as_ref().map(|axis| axis.label().to_owned()),
            reversed: overlay.reversed,
        })
        .collect()
}

pub(super) fn resolve_axis_overlay(
    document: u64,
    datums: &WorkGeometryEvaluation,
    overlay: &GuiMoveBodyEntryOverlay,
) -> Option<MoveBodyAxisOverlay> {
    if !matches!(
        overlay.kind,
        GuiMoveBodyEntryKind::AlongRay | GuiMoveBodyEntryKind::RotateAboutLine
    ) {
        return None;
    }
    let axis = overlay.axis.as_ref()?;
    let (origin, base_dir) = match axis {
        GuiMoveBodyAxisRef::OriginX => ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        GuiMoveBodyAxisRef::OriginY => ([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        GuiMoveBodyAxisRef::OriginZ => ([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        GuiMoveBodyAxisRef::WorkAxis { id, .. } => {
            let line = datums.axis(*id).ok()?;
            (line.origin(), line.direction())
        }
    };
    let direction = if overlay.reversed {
        [-base_dir[0], -base_dir[1], -base_dir[2]]
    } else {
        base_dir
    };
    Some(MoveBodyAxisOverlay {
        document,
        kind: overlay.kind,
        origin,
        direction,
        reversed: overlay.reversed,
    })
}

/// Build blue axis and directional arrowhead segments for the 3D viewport overlay.
pub(in crate::owner) fn axis_overlay_segments(
    overlay: &MoveBodyAxisOverlay,
    bounds: Option<[[f64; 3]; 2]>,
) -> Vec<ViewportDatumAxis> {
    let Ok(line) = WorkAxisLine::new(overlay.origin, overlay.direction) else {
        return Vec::new();
    };
    let endpoints = super::super::owner_work_axis::axis_display_endpoints(line, bounds);
    let blue = Rgba {
        r: 0.22,
        g: 0.56,
        b: 0.98,
        a: 1.0,
    };
    let dir = line.direction();
    let span = ((endpoints[1][0] - endpoints[0][0]).powi(2)
        + (endpoints[1][1] - endpoints[0][1]).powi(2)
        + (endpoints[1][2] - endpoints[0][2]).powi(2))
    .sqrt()
    .max(1.0);
    let mut axes = Vec::new();
    let main_axis = ViewportDatumAxis {
        endpoints,
        color: blue.clone(),
        width: 2.5,
        selected: true,
    };
    if main_axis.validate().is_ok() {
        axes.push(main_axis);
    }
    let perp = perpendicular_unit(dir);
    let binormal = cross(dir, perp);
    let head_len = (span * 0.14).clamp(0.25, 1.2);
    let head_w = head_len * 0.45;
    let tip = endpoints[1];
    match overlay.kind {
        GuiMoveBodyEntryKind::AlongRay => {
            for sign in [-1.0, 1.0] {
                let wing = [
                    tip[0] - dir[0] * head_len + perp[0] * (head_w * sign),
                    tip[1] - dir[1] * head_len + perp[1] * (head_w * sign),
                    tip[2] - dir[2] * head_len + perp[2] * (head_w * sign),
                ];
                let seg = ViewportDatumAxis {
                    endpoints: [tip, wing],
                    color: blue.clone(),
                    width: 2.5,
                    selected: true,
                };
                if seg.validate().is_ok() {
                    axes.push(seg);
                }
            }
        }
        GuiMoveBodyEntryKind::RotateAboutLine => {
            let center = [
                0.5 * (endpoints[0][0] + endpoints[1][0]),
                0.5 * (endpoints[0][1] + endpoints[1][1]),
                0.5 * (endpoints[0][2] + endpoints[1][2]),
            ];
            let radius = (span * 0.22).clamp(0.35, 1.5);
            let steps = 6;
            let sweep = std::f64::consts::FRAC_PI_2;
            let mut prev = add_scaled(center, perp, radius);
            for step in 1..=steps {
                let theta = sweep * (step as f64 / steps as f64);
                let next = [
                    center[0] + radius * (theta.cos() * perp[0] + theta.sin() * binormal[0]),
                    center[1] + radius * (theta.cos() * perp[1] + theta.sin() * binormal[1]),
                    center[2] + radius * (theta.cos() * perp[2] + theta.sin() * binormal[2]),
                ];
                let arc_seg = ViewportDatumAxis {
                    endpoints: [prev, next],
                    color: blue.clone(),
                    width: 2.5,
                    selected: true,
                };
                if arc_seg.validate().is_ok() {
                    axes.push(arc_seg);
                }
                prev = next;
            }
            let tangent = [
                -sweep.sin() * perp[0] + sweep.cos() * binormal[0],
                -sweep.sin() * perp[1] + sweep.cos() * binormal[1],
                -sweep.sin() * perp[2] + sweep.cos() * binormal[2],
            ];
            let wing = [
                prev[0] - tangent[0] * (head_len * 0.7) + dir[0] * (head_w * 0.7),
                prev[1] - tangent[1] * (head_len * 0.7) + dir[1] * (head_w * 0.7),
                prev[2] - tangent[2] * (head_len * 0.7) + dir[2] * (head_w * 0.7),
            ];
            let head_seg = ViewportDatumAxis {
                endpoints: [prev, wing],
                color: blue,
                width: 2.5,
                selected: true,
            };
            if head_seg.validate().is_ok() {
                axes.push(head_seg);
            }
        }
        GuiMoveBodyEntryKind::FreeDrag => {}
    }
    axes
}

fn definition_to_entries(
    snapshot: &DocumentSnapshot,
    definition: &MoveBodyDefinition,
) -> Vec<GuiMoveBodyEntry> {
    let meta = definition.metadata();
    definition
        .operations()
        .iter()
        .enumerate()
        .map(|(index, op)| operation_to_entry(snapshot, *op, meta.get(index)))
        .collect()
}

fn operation_to_entry(
    snapshot: &DocumentSnapshot,
    operation: MoveBodyOperation,
    meta: Option<&MoveBodyOperationMeta>,
) -> GuiMoveBodyEntry {
    match operation {
        MoveBodyOperation::Translation([x, y, z]) => GuiMoveBodyEntry {
            kind: GuiMoveBodyEntryKind::FreeDrag,
            x: format_length(snapshot, x),
            y: format_length(snapshot, y),
            z: format_length(snapshot, z),
            offset: "0 mm".into(),
            angle: "0 deg".into(),
            axis: None,
            reversed: false,
        },
        MoveBodyOperation::AlongRay {
            direction,
            distance,
        } => {
            let (axis, reversed) = axis_from_direction_and_meta(direction, meta);
            GuiMoveBodyEntry {
                kind: GuiMoveBodyEntryKind::AlongRay,
                x: "0 mm".into(),
                y: "0 mm".into(),
                z: "0 mm".into(),
                offset: format_length(snapshot, distance),
                angle: "0 deg".into(),
                axis,
                reversed,
            }
        }
        MoveBodyOperation::Rotation {
            direction, angle, ..
        } => {
            let (axis, reversed) = axis_from_direction_and_meta(direction, meta);
            GuiMoveBodyEntry {
                kind: GuiMoveBodyEntryKind::RotateAboutLine,
                x: "0 mm".into(),
                y: "0 mm".into(),
                z: "0 mm".into(),
                offset: "0 mm".into(),
                angle: format_angle(snapshot, angle),
                axis,
                reversed,
            }
        }
    }
}

fn axis_from_direction_and_meta(
    direction: [f64; 3],
    meta: Option<&MoveBodyOperationMeta>,
) -> (Option<GuiMoveBodyAxisRef>, bool) {
    if let Some(meta) = meta
        && let Some(label) = meta.axis_label.as_deref()
    {
        let axis = match label {
            "X Axis" => GuiMoveBodyAxisRef::OriginX,
            "Y Axis" => GuiMoveBodyAxisRef::OriginY,
            "Z Axis" => GuiMoveBodyAxisRef::OriginZ,
            other => GuiMoveBodyAxisRef::WorkAxis {
                id: FeatureId(0),
                label: other.to_owned(),
            },
        };
        return (Some(axis), meta.reversed);
    }
    let ax = direction[0].abs();
    let ay = direction[1].abs();
    let az = direction[2].abs();
    if ax >= ay && ax >= az && ax > 0.0 {
        (Some(GuiMoveBodyAxisRef::OriginX), direction[0] < 0.0)
    } else if ay >= ax && ay >= az && ay > 0.0 {
        (Some(GuiMoveBodyAxisRef::OriginY), direction[1] < 0.0)
    } else if az > 0.0 {
        (Some(GuiMoveBodyAxisRef::OriginZ), direction[2] < 0.0)
    } else {
        (None, false)
    }
}

fn format_length(snapshot: &DocumentSnapshot, length: DatumLength) -> String {
    match length {
        DatumLength::Parameter(id) => snapshot
            .parameters
            .get(id)
            .map(|param| param.name.clone())
            .unwrap_or_else(|| "0 mm".into()),
        DatumLength::Constant(cm) => {
            let mm = cm * 10.0;
            format!("{} mm", format_number(mm))
        }
    }
}

fn format_angle(snapshot: &DocumentSnapshot, angle: DatumAngle) -> String {
    if let Some(id) = angle.parameter_id()
        && let Some(param) = snapshot.parameters.get(id)
    {
        return param.name.clone();
    }
    let degrees = angle
        .resolve(&snapshot.parameters)
        .unwrap_or(0.0)
        .to_degrees();
    format!("{} deg", format_number(degrees))
}

fn format_number(value: f64) -> String {
    let cleaned = if value.abs() < 1e-9 { 0.0 } else { value };
    let rounded = cleaned.round();
    if (cleaned - rounded).abs() < 1e-6 {
        format!("{}", rounded as i64)
    } else {
        format!("{cleaned:.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

pub(super) fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn perpendicular_unit(dir: [f64; 3]) -> [f64; 3] {
    let reference = if dir[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let v = cross(dir, reference);
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-12 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add_scaled(origin: [f64; 3], dir: [f64; 3], scale: f64) -> [f64; 3] {
    [
        origin[0] + dir[0] * scale,
        origin[1] + dir[1] * scale,
        origin[2] + dir[2] * scale,
    ]
}
