// SPDX-License-Identifier: GPL-2.0-only
//! Remaining single-assembly parity wire handlers: extended constraints (6), `joints.setOrigin`,
//! end-of-features (2), `setFlexibleChild`, `pattern.elementReposition`, and `substitute` (#4308).

use crate::{
    document::{AssemblyDocument, identity_transform},
    slices::{
        wire::{decode_json, encode_json, to_occurrence_info, wire_err},
        wire_relations::{add_constraint, validate_geom_ref},
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;

pub(super) fn try_dispatch_query(
    doc: &AssemblyDocument,
    method: &str,
) -> Option<Result<String, DomainError>> {
    if method != METHOD_ASSEMBLY_GET_END_OF_FEATURES {
        return None;
    }
    let pos = doc.wire_state().end_of_features;
    Some(encode_json(&EndOfFeaturesResult {
        position: pos,
        rolled_back: pos >= 0,
    }))
}

pub(super) fn try_dispatch_command(
    doc: &mut AssemblyDocument,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL => {
            let a: AddTransitionalArgs = decode_json(method, json).ok()?;
            add_constraint(doc, "transitional", "Transitional", a.a, a.b, 0.0, "")
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE => {
            let a: AddRotateRotateArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            add_constraint(doc, "rotateRotate", "Rotation", a.a, a.b, a.ratio, "")
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE => {
            let a: AddRotateTranslateArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            add_constraint(
                doc,
                "rotateTranslate",
                "Rotation-Translation",
                a.a,
                a.b,
                a.distance,
                "",
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE => {
            let a: AddTranslateTranslateArgs = match decode_json(method, json) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            add_constraint(
                doc,
                "translateTranslate",
                "Translation",
                a.a,
                a.b,
                a.ratio,
                "",
            )
        }
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM => handle_add_custom(doc, json),
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP => handle_snap(doc, json),
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN => handle_joint_set_origin(doc, json),
        METHOD_ASSEMBLY_GET_END_OF_FEATURES => {
            let pos = doc.wire_state().end_of_features;
            encode_json(&EndOfFeaturesResult {
                position: pos,
                rolled_back: pos >= 0,
            })
        }
        METHOD_ASSEMBLY_SET_END_OF_FEATURES => handle_set_end_of_features(doc, json),
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD => handle_set_flexible_child(doc, json),
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION => handle_pattern_reposition(doc, json),
        METHOD_ASSEMBLY_SUBSTITUTE => handle_substitute(doc, json),
        _ => return None,
    })
}

fn handle_add_custom(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: AddCustomArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM, json)?;
    if args.kind.trim().is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
            "non-empty custom constraint kind",
        ));
    }
    add_constraint(doc, "custom", "Custom", args.a, args.b, 0.0, "")
}

fn handle_snap(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SnapConstraintArgs = decode_json(METHOD_ASSEMBLY_CONSTRAINTS_SNAP, json)?;
    let (kind, prefix) = match args.prefer.trim().to_ascii_lowercase().as_str() {
        "" | "mate" => ("mate", "Mate"),
        "flush" => ("flush", "Flush"),
        "insert" => ("insert", "Insert"),
        "tangent" => ("tangent", "Tangent"),
        "angle" => ("angle", "Angle"),
        other => {
            return Err(wire_err(
                METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
                format!("mate|flush|insert|tangent|angle, got {other:?}"),
            ));
        }
    };
    add_constraint(doc, kind, prefix, args.a, args.b, 0.0, "")
}

fn handle_joint_set_origin(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SetJointOriginArgs = decode_json(METHOD_ASSEMBLY_JOINTS_SET_ORIGIN, json)?;
    if args.which != 1 && args.which != 2 {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            format!("which 1 or 2, got {}", args.which),
        ));
    }
    if !args.x_offset.is_finite() || !args.y_offset.is_finite() {
        return Err(wire_err(
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            "finite xOffset and yOffset",
        ));
    }
    let mode = match args.mode.as_str() {
        "infer" => "",
        "offset" => "offset",
        "betweenTwoFaces" => "betweenTwoFaces",
        other => {
            return Err(wire_err(
                METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
                format!("infer|offset|betweenTwoFaces, got {other:?}"),
            ));
        }
    };
    if mode == "betweenTwoFaces" {
        validate_geom_ref(doc, &args.face_a)?;
        validate_geom_ref(doc, &args.face_b)?;
    }
    let updated = doc.mutate_wire_state(|st| {
        let Some(j) = st.joints.iter_mut().find(|j| j.id == args.id) else {
            return Err(wire_err(
                METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
                format!("existing joint id, got {}", args.id),
            ));
        };
        let (ox, oy) = if mode == "offset" {
            (args.x_offset, args.y_offset)
        } else {
            (0.0, 0.0)
        };
        if args.which == 1 {
            j.origin_one_mode = mode.into();
            j.origin_one_x_offset = ox;
            j.origin_one_y_offset = oy;
        } else {
            j.origin_two_mode = mode.into();
            j.origin_two_x_offset = ox;
            j.origin_two_y_offset = oy;
        }
        Ok(j.clone())
    })?;
    encode_json(&AssemblyJointResult { joint: updated })
}

fn handle_set_end_of_features(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetEndOfFeaturesArgs = decode_json(METHOD_ASSEMBLY_SET_END_OF_FEATURES, json)?;
    let position = if args.position < 0 { -1 } else { args.position };
    doc.mutate_wire_state(|st| {
        st.end_of_features = position;
    });
    encode_json(&AssemblyFeaturesResult {
        features: Some(Vec::new()),
        end_of_features: position,
        rolled_back: position >= 0,
    })
}

fn handle_set_flexible_child(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetFlexibleChildArgs = decode_json(METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD, json)?;
    if args.child.trim().is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
            "non-empty child occurrence name",
        ));
    }
    let cells = if args.transform.cells == [0.0; 16] {
        identity_transform()
    } else {
        args.transform.cells.to_vec()
    };
    let row = doc.edit_occurrence_by_id(args.occurrence, |occ| {
        if !occ.flexible {
            return Err(wire_err(
                METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
                format!("flexible occurrence {}", args.occurrence),
            ));
        }
        occ.child_transforms.insert(args.child, cells);
        Ok(occ.clone())
    })??;
    encode_json(&OccurrenceResult {
        occurrence: to_occurrence_info(&row)?,
    })
}

fn handle_pattern_reposition(
    doc: &mut AssemblyDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: RepositionPatternElementArgs =
        decode_json(METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION, json)?;
    let cells = if args.transform.cells == [0.0; 16] {
        identity_transform()
    } else {
        args.transform.cells.to_vec()
    };
    let (target_occ, info) = doc.mutate_wire_state(|st| {
        let Some(pat) = st.patterns.iter_mut().find(|p| p.info.id == args.pattern) else {
            return Err(wire_err(
                METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
                format!("existing pattern id, got {}", args.pattern),
            ));
        };
        let Some(elems) = pat.info.elements.as_mut() else {
            return Err(wire_err(
                METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
                "pattern with elements",
            ));
        };
        let Some(pos) = elems.iter().position(|e| e.index == args.element) else {
            return Err(wire_err(
                METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
                format!(
                    "element index in pattern {}, got {}",
                    args.pattern, args.element
                ),
            ));
        };
        elems[pos].repositioned = true;
        let occ = pat.element_occurrences.get(pos).copied();
        Ok((occ, pat.info.clone()))
    })?;
    if let Some(occ_id) = target_occ {
        let _ = doc.set_occurrence_transform(occ_id, cells);
    }
    encode_json(&CreatePatternResult {
        pattern: info,
        created: None,
    })
}

fn handle_substitute(doc: &mut AssemblyDocument, json: &str) -> Result<String, DomainError> {
    let args: SubstituteComponentsArgs = decode_json(METHOD_ASSEMBLY_SUBSTITUTE, json)?;
    let sources = args.sources.unwrap_or_default();
    if sources.is_empty() {
        return Err(wire_err(
            METHOD_ASSEMBLY_SUBSTITUTE,
            "at least one source occurrence",
        ));
    }
    for &src_id in &sources {
        if !doc.occurrences().iter().any(|o| o.session_id == src_id) {
            return Err(wire_err(
                METHOD_ASSEMBLY_SUBSTITUTE,
                format!("existing occurrence id, got {src_id}"),
            ));
        }
    }
    let cells = if args.transform.cells == [0.0; 16] {
        identity_transform()
    } else {
        args.transform.cells.to_vec()
    };
    let name = if args.name.trim().is_empty() {
        format!("Substitute:{}", doc.occurrences().len() + 1)
    } else {
        args.name
    };
    let sub_id = doc.place_occurrence(name, format!("doc:{}", args.document), cells)?;
    let row = doc.edit_occurrence_by_id(sub_id, |occ| {
        occ.substitute = true;
        occ.grounded = false;
        occ.clone()
    })?;
    for src_id in sources {
        let _ = doc.set_occurrence_suppressed(src_id, true);
    }
    encode_json(&OccurrenceResult {
        occurrence: to_occurrence_info(&row)?,
    })
}
