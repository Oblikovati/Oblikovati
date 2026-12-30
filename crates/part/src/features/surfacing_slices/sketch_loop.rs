// SPDX-License-Identifier: GPL-2.0-only
//! The closed loop of sketch curves that a boundary patch fills (#4432).
use super::primary_values::profile_with;
use crate::{
    document::PartDocument,
    feature::surfacing_feature::sketch2d_curves,
    features::panel_input::{PanelInput, PickedSketch, SketchPick},
    sketch::SketchPlane,
    surfacing::NurbsCurve3D,
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The arguments of the profile that the selected curves of a sketch make. A selection that is not
/// only sketch curves gives nothing. With `chained`, one curve stands for all of its loop.
pub(super) fn sketch_loop(
    input: &mut PanelInput<'_>,
    field: &'static str,
    chained: bool,
) -> Result<Option<Value>, DomainError> {
    let is_curve = |item: &String| item.starts_with("sketch:") && item.contains("/entity/");
    if !input.required_picks(field)?.iter().all(is_curve) {
        return Ok(None);
    }
    let picks = input.sketch_picks(field)?;
    let sketch = picks[0].sketch;
    if picks.iter().any(|pick| pick.sketch != sketch) {
        return Err(input.refuse(field, "curves of one sketch"));
    }
    let curves = loop_curves(input, sketch, &picks, chained)?;
    loop_arguments(input, field, sketch, &curves).map(Some)
}

/// One profile that the curves close, or the two curves of an open patch.
fn loop_arguments(
    input: &PanelInput<'_>,
    field: &'static str,
    sketch: PickedSketch,
    curves: &BTreeSet<u64>,
) -> Result<Value, DomainError> {
    let mut args = json!({ "sketchIndex": sketch.index, "profileIndex": 0 });
    if let Some(profile) = profile_with(input.doc, sketch.id, curves, false) {
        args["profileIndex"] = json!(profile);
    } else if two_curves_meet(input.doc, sketch.id, curves) {
        let item = |curve: &u64| format!("sketch:{}/entity/{curve}", sketch.id.0);
        args["edgeLoopRefs"] = curves.iter().map(item).collect();
    } else {
        return Err(input.refuse(field, not_a_loop(curves.len())));
    }
    Ok(args)
}

/// Two curves with one common end hold a patch that is open at its third side.
fn two_curves_meet(doc: &PartDocument, sketch: DocumentSketchId, curves: &BTreeSet<u64>) -> bool {
    let Ok(placed) = doc.sketches().get(sketch) else {
        return false;
    };
    let all = sketch2d_curves(placed.geometry(), SketchPlane::xy()).unwrap_or_default();
    let selected = all.iter().filter(|(id, _)| curves.contains(&id.0));
    let ends: Vec<[[f64; 3]; 2]> = selected.map(|(_, curve)| ends_of(curve)).collect();
    let [one, other] = ends.as_slice() else {
        return false;
    };
    let near = |a: &[f64; 3], b: &[f64; 3]| vec3::dist(*a, *b) <= SPATIAL_CLOSURE_TOL_CM;
    let is_closed = [one, other].iter().any(|[from, to]| near(from, to));
    !is_closed && one.iter().any(|end| other.iter().any(|at| near(end, at)))
}

fn ends_of(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (from, to) = curve.domain();
    [curve.eval(from), curve.eval(to)]
}

fn not_a_loop(count: usize) -> String {
    format!(
        "the closed loop of one profile, or two curves that meet, got {count} curves that do not make one"
    )
}

fn loop_curves(
    input: &PanelInput<'_>,
    sketch: PickedSketch,
    picks: &[SketchPick],
    chained: bool,
) -> Result<BTreeSet<u64>, DomainError> {
    let mut curves = BTreeSet::new();
    for (_, curve) in picks.iter().filter_map(|pick| pick.item.as_ref()) {
        curves.insert(*curve);
        if chained {
            let chain = input
                .doc
                .curves_in_chain(sketch.id, SketchEntityId(*curve))?;
            curves.extend(chain.iter().map(|curve| curve.0));
        }
    }
    Ok(curves)
}
