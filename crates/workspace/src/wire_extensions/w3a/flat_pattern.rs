// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `flatPattern.*` (16 methods).
use super::sheet_metal::{BendRecord, CenterlineRecord, OrientationRecord, SheetMetalDocState};
use crate::wire_extensions::WorkspaceWireDocAccess;
use oblikovati_api::{Error, types::Point2d, wire::*};
use std::collections::BTreeMap;

/// All `flatPattern.*` wire methods.
pub const FLAT_PATTERN_METHODS: [&str; 16] = [
    METHOD_FLAT_PATTERN_ACTIVATE_ORIENTATION,
    METHOD_FLAT_PATTERN_ADD_CENTERLINE,
    METHOD_FLAT_PATTERN_ADD_ORIENTATION,
    METHOD_FLAT_PATTERN_DELETE_CENTERLINE,
    METHOD_FLAT_PATTERN_DELETE_ORIENTATION,
    METHOD_FLAT_PATTERN_EDGES_OF_TYPE,
    METHOD_FLAT_PATTERN_FACES,
    METHOD_FLAT_PATTERN_GET_SETTINGS,
    METHOD_FLAT_PATTERN_LIST_BEND_ORDER,
    METHOD_FLAT_PATTERN_LIST_CENTERLINES,
    METHOD_FLAT_PATTERN_LIST_ORIENTATIONS,
    METHOD_FLAT_PATTERN_LIST_PLATES,
    METHOD_FLAT_PATTERN_LIST_PUNCHES,
    METHOD_FLAT_PATTERN_MAP_ENTITY,
    METHOD_FLAT_PATTERN_SET_BEND_ORDER,
    METHOD_FLAT_PATTERN_SET_SETTINGS,
];

pub(crate) fn dispatch(
    files: &dyn WorkspaceWireDocAccess,
    docs: &mut BTreeMap<u64, SheetMetalDocState>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (doc_id, _) = files.active_sheet_metal_part()?;
    let state = docs.entry(doc_id).or_default();
    match method {
        METHOD_FLAT_PATTERN_LIST_ORIENTATIONS => encode_orientations(state),
        METHOD_FLAT_PATTERN_ADD_ORIENTATION => {
            add_orientation(state, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_FLAT_PATTERN_ACTIVATE_ORIENTATION => {
            activate_orientation(state, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_FLAT_PATTERN_DELETE_ORIENTATION => {
            delete_orientation(state, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_FLAT_PATTERN_EDGES_OF_TYPE => {
            edges_of_type(state, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_FLAT_PATTERN_FACES => faces(state),
        METHOD_FLAT_PATTERN_MAP_ENTITY => {
            map_entity(crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_FLAT_PATTERN_LIST_PLATES => list_plates(state),
        METHOD_FLAT_PATTERN_LIST_PUNCHES => crate::host::encode_wire_reply(&PunchesResult {
            punches: Some(Vec::new()),
        }),
        METHOD_FLAT_PATTERN_GET_SETTINGS => crate::host::encode_wire_reply(&SettingsResult {
            settings: FlatPatternSettings {
                defer_update: state.defer_update,
            },
        }),
        METHOD_FLAT_PATTERN_SET_SETTINGS => {
            let args: SetSettingsArgs = crate::host::decode_wire_arguments(method, request)?;
            state.defer_update = args.defer_update;
            crate::host::encode_wire_reply(&SettingsResult {
                settings: FlatPatternSettings {
                    defer_update: state.defer_update,
                },
            })
        }
        METHOD_FLAT_PATTERN_LIST_BEND_ORDER => encode_bend_order(state),
        METHOD_FLAT_PATTERN_SET_BEND_ORDER => {
            set_bend_order(state, crate::host::decode_wire_arguments(method, request)?)
        }
        METHOD_FLAT_PATTERN_ADD_CENTERLINE => {
            let args: AddCenterlineArgs = crate::host::decode_wire_arguments(method, request)?;
            state.centerlines.push(CenterlineRecord {
                start: args.start,
                end: args.end,
            });
            encode_centerlines(state)
        }
        METHOD_FLAT_PATTERN_LIST_CENTERLINES => encode_centerlines(state),
        METHOD_FLAT_PATTERN_DELETE_CENTERLINE => {
            let args: DeleteCenterlineArgs = crate::host::decode_wire_arguments(method, request)?;
            let idx = usize::try_from(args.index).map_err(|_| {
                Error(format!(
                    "flatPattern.deleteCenterline: index {} out of range",
                    args.index
                ))
            })?;
            if idx >= state.centerlines.len() {
                return Err(Error(format!(
                    "flatPattern.deleteCenterline: index {} out of range (have {})",
                    args.index,
                    state.centerlines.len()
                )));
            }
            state.centerlines.remove(idx);
            encode_centerlines(state)
        }
        _ => Err(Error(format!("flatPattern: unsupported method {method:?}"))),
    }
}

fn add_orientation(
    state: &mut SheetMetalDocState,
    args: AddOrientationArgs,
) -> Result<Vec<u8>, Error> {
    let name = args.name.trim();
    if name.is_empty() {
        return Err(Error(
            "flatPattern.addOrientation: name must not be empty".into(),
        ));
    }
    if state.orientations.iter().any(|o| o.name == name) {
        return Err(Error(format!(
            "flatPattern.addOrientation: orientation {name:?} already exists"
        )));
    }
    let alignment_type = match args.alignment_type.trim() {
        "" | "horizontal" => "horizontal".to_string(),
        "vertical" => "vertical".to_string(),
        other => {
            return Err(Error(format!(
                "flatPattern: alignmentType {other:?}: want horizontal|vertical"
            )));
        }
    };
    let axis = args.alignment_axis.trim();
    if !axis.is_empty()
        && (!axis.len().is_multiple_of(2) || !axis.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(Error(format!(
            "flatPattern: alignmentAxis {axis:?} is not a hex reference key"
        )));
    }
    let record = OrientationRecord {
        name: name.into(),
        alignment_type,
        alignment_rotation_deg: args.alignment_rotation,
        alignment_axis_hex: axis.to_ascii_lowercase(),
        flip_alignment_axis: args.flip_alignment_axis,
        flip_base_face: args.flip_base_face,
    };
    state.orientations.push(record.clone());
    if args.activate {
        state.active_orientation = record.name.clone();
    }
    crate::host::encode_wire_reply(&OrientationResult {
        orientation: orientation_to_wire(state, &record),
    })
}

fn activate_orientation(
    state: &mut SheetMetalDocState,
    args: ActivateOrientationArgs,
) -> Result<Vec<u8>, Error> {
    let name = args.name.trim();
    let Some(found) = state.orientations.iter().find(|o| o.name == name).cloned() else {
        return Err(Error(format!(
            "flatPattern.activateOrientation: no orientation named {name:?}"
        )));
    };
    state.active_orientation = found.name.clone();
    crate::host::encode_wire_reply(&OrientationResult {
        orientation: orientation_to_wire(state, &found),
    })
}

fn delete_orientation(
    state: &mut SheetMetalDocState,
    args: DeleteOrientationArgs,
) -> Result<Vec<u8>, Error> {
    let name = args.name.trim();
    if name == "Default" {
        return Err(Error(
            "flatPattern.deleteOrientation: cannot delete the Default orientation".into(),
        ));
    }
    let Some(pos) = state.orientations.iter().position(|o| o.name == name) else {
        return Err(Error(format!(
            "flatPattern.deleteOrientation: no orientation named {name:?}"
        )));
    };
    state.orientations.remove(pos);
    if state.active_orientation == name {
        state.active_orientation = "Default".into();
    }
    encode_orientations(state)
}

fn encode_orientations(state: &SheetMetalDocState) -> Result<Vec<u8>, Error> {
    let list = state
        .orientations
        .iter()
        .map(|o| orientation_to_wire(state, o))
        .collect();
    crate::host::encode_wire_reply(&OrientationsResult {
        orientations: Some(list),
    })
}

fn orientation_to_wire(
    state: &SheetMetalDocState,
    or: &OrientationRecord,
) -> FlatPatternOrientationInfo {
    let (length, width) = if state.unfolded {
        let theta = or.alignment_rotation_deg.to_radians();
        let c = theta.cos().abs();
        let s = theta.sin().abs();
        let rot_l = state.flat_width_cm * c + state.flat_height_cm * s;
        let rot_w = state.flat_width_cm * s + state.flat_height_cm * c;
        if or.alignment_type == "vertical" {
            (rot_w, rot_l)
        } else {
            (rot_l, rot_w)
        }
    } else {
        (0.0, 0.0)
    };
    FlatPatternOrientationInfo {
        name: or.name.clone(),
        alignment_type: or.alignment_type.clone(),
        alignment_rotation: or.alignment_rotation_deg,
        alignment_axis: or.alignment_axis_hex.clone(),
        flip_alignment_axis: or.flip_alignment_axis,
        flip_base_face: or.flip_base_face,
        active: state.active_orientation == or.name,
        length,
        width,
    }
}

fn edges_of_type(state: &SheetMetalDocState, args: EdgesOfTypeArgs) -> Result<Vec<u8>, Error> {
    let filter = match args.type_.trim() {
        "" => None,
        "bendUp" => Some("bendUp"),
        "bendDown" => Some("bendDown"),
        "tangent" => Some("tangent"),
        other => {
            return Err(Error(format!(
                "flatPattern: edge type {other:?}: want bendUp|bendDown|tangent"
            )));
        }
    };
    let w = state.flat_width_cm;
    let h = state.flat_height_cm;
    let mut edges = Vec::new();
    for (i, b) in state.bends.iter().enumerate() {
        let kind = if b.fold_down { "bendDown" } else { "bendUp" };
        if filter.is_some_and(|want| want != kind) {
            continue;
        }
        let x = (i as f64 + 1.0) * (w / (state.bends.len() as f64 + 1.0));
        edges.push(FlatEdgeInfo {
            start: Point2d { x, y: 0.0 },
            end: Point2d { x, y: h },
            type_: kind.into(),
            angle: b.angle_deg,
        });
    }
    crate::host::encode_wire_reply(&EdgesResult { edges: Some(edges) })
}

fn faces(state: &SheetMetalDocState) -> Result<Vec<u8>, Error> {
    let area = state.flat_width_cm * state.flat_height_cm;
    crate::host::encode_wire_reply(&FacesResult {
        faces: Some(vec![
            FlatFaceInfo {
                type_: "front".into(),
                area,
            },
            FlatFaceInfo {
                type_: "back".into(),
                area,
            },
        ]),
    })
}

fn map_entity(args: MapEntityArgs) -> Result<Vec<u8>, Error> {
    if args.key.is_empty() {
        return crate::host::encode_wire_reply(&MapEntityResult {
            key: String::new(),
            kind: String::new(),
            found: false,
        });
    }
    let mapped = if args.to_flat {
        args.key
            .strip_prefix("folded:")
            .map(|rest| format!("flat:{rest}"))
            .unwrap_or_else(|| format!("flat:{}", args.key))
    } else {
        args.key
            .strip_prefix("flat:")
            .map(|rest| format!("folded:{rest}"))
            .unwrap_or_else(|| format!("folded:{}", args.key))
    };
    crate::host::encode_wire_reply(&MapEntityResult {
        key: mapped,
        kind: "face".into(),
        found: true,
    })
}

fn list_plates(state: &SheetMetalDocState) -> Result<Vec<u8>, Error> {
    let area = state.flat_width_cm * state.flat_height_cm;
    crate::host::encode_wire_reply(&PlatesResult {
        plates: Some(vec![PlateInfo {
            index: 0,
            length: state.flat_width_cm,
            width: state.flat_height_cm,
            area,
        }]),
    })
}

fn encode_bend_order(state: &SheetMetalDocState) -> Result<Vec<u8>, Error> {
    let ordered: Vec<&BendRecord> = if state.bend_order.is_empty() {
        state.bends.iter().collect()
    } else {
        let mut out = Vec::with_capacity(state.bends.len());
        for name in &state.bend_order {
            if let Some(b) = state.bends.iter().find(|b| &b.feature == name) {
                out.push(b);
            }
        }
        for b in &state.bends {
            if !state.bend_order.contains(&b.feature) {
                out.push(b);
            }
        }
        out
    };
    let bends = ordered
        .into_iter()
        .enumerate()
        .map(|(i, b)| BendOrderInfo {
            feature: b.feature.clone(),
            order: (i + 1) as i64,
            angle: b.angle_deg,
            radius: b.radius_cm,
        })
        .collect();
    crate::host::encode_wire_reply(&BendOrderResult { bends: Some(bends) })
}

fn set_bend_order(
    state: &mut SheetMetalDocState,
    args: SetBendOrderArgs,
) -> Result<Vec<u8>, Error> {
    let requested = args.order.unwrap_or_default();
    for name in &requested {
        if !state.bends.iter().any(|b| &b.feature == name) {
            return Err(Error(format!(
                "flatPattern.setBendOrder: unknown bend feature {name:?}"
            )));
        }
    }
    state.bend_order = requested;
    encode_bend_order(state)
}

fn encode_centerlines(state: &SheetMetalDocState) -> Result<Vec<u8>, Error> {
    let centerlines = state
        .centerlines
        .iter()
        .enumerate()
        .map(|(i, c)| CenterlineInfo {
            index: i as i64,
            start: c.start,
            end: c.end,
        })
        .collect();
    crate::host::encode_wire_reply(&CenterlinesResult {
        centerlines: Some(centerlines),
    })
}
