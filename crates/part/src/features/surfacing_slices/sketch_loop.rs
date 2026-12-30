// SPDX-License-Identifier: GPL-2.0-only
//! The closed loop of sketch curves that a boundary patch fills (#4432).
use super::primary_values::profile_with;
use crate::features::panel_input::{PanelInput, PickedSketch, SketchPick};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchEntityId;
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
    let profile = profile_with(input.doc, sketch.id, &curves, false);
    let profile = profile.ok_or_else(|| input.refuse(field, not_a_loop(curves.len())))?;
    let args = json!({ "sketchIndex": sketch.index, "profileIndex": profile });
    Ok(Some(args))
}

fn not_a_loop(count: usize) -> String {
    format!("the closed loop of one profile, got {count} curves that do not make one")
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
