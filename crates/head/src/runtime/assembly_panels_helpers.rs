// SPDX-License-Identifier: GPL-2.0-only
//! Pure control-reading and geometry-reference helpers for [`super::assembly_panels_commit`] (#4302).

use oblikovati_api::{
    types::{
        ENVELOPE_NONE, ENVELOPE_PER_PART, ENVELOPE_WHOLE, Matrix, REMOVE_NONE, REMOVE_SMALL_PARTS,
        ShrinkwrapEnvelopeStyle, ShrinkwrapRemoveStyle,
    },
    wire::{
        ConstraintGeomRef, CreatePatternArgs, METHOD_ASSEMBLY_JOINTS_ADD_BALL,
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL, METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID, METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
    },
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};

pub(super) fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

/// Positive picked occurrence ids, or `None` so the host applies its own selection.
pub(super) fn picked_occurrence_ids(picks: &[(u64, String)]) -> Option<Vec<u64>> {
    let ids: Vec<u64> = picks
        .iter()
        .map(|(id, _)| *id)
        .filter(|&id| id > 0)
        .collect();
    (!ids.is_empty()).then_some(ids)
}

/// Shrinkwrap `style` choice to the wire envelope style.
pub(super) fn shrinkwrap_envelope_style(style: &str) -> ShrinkwrapEnvelopeStyle {
    if style == "Maintain Each Solid" {
        ENVELOPE_PER_PART
    } else {
        ENVELOPE_WHOLE
    }
}

/// Simplify `envelopes` choice to the wire envelope style.
pub(super) fn simplify_envelope_style(choice: &str) -> ShrinkwrapEnvelopeStyle {
    match choice {
        "All in One Envelope" => ENVELOPE_WHOLE,
        "Each Top Level" | "Each Part" => ENVELOPE_PER_PART,
        _ => ENVELOPE_NONE,
    }
}

/// A positive minimum part volume removes small parts; zero keeps every part.
pub(super) fn remove_style_for_min_volume(min_volume_cm3: f64) -> ShrinkwrapRemoveStyle {
    if min_volume_cm3 > 0.0 {
        REMOVE_SMALL_PARTS
    } else {
        REMOVE_NONE
    }
}

pub(super) fn joint_method_for_choice(choice: &str) -> &'static str {
    match choice {
        "Rotational" => METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        "Slider" => METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "Cylindrical" => METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        "Planar" => METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
        "Ball" => METHOD_ASSEMBLY_JOINTS_ADD_BALL,
        _ => METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
    }
}

pub(super) fn build_pattern_args(
    seed: u64,
    circular: bool,
    count: i64,
    spacing: f64,
) -> CreatePatternArgs {
    if circular {
        return CreatePatternArgs {
            kind: "circular".into(),
            seed,
            count,
            angle: 45.0,
            axis: [0.0, 0.0, 1.0],
            ..CreatePatternArgs::default()
        };
    }
    CreatePatternArgs {
        kind: "rectangular".into(),
        seed,
        count1: count,
        spacing1: spacing,
        direction1: [1.0, 0.0, 0.0],
        count2: 1,
        spacing2: spacing,
        direction2: [0.0, 1.0, 0.0],
        ..CreatePatternArgs::default()
    }
}

pub(super) fn two_geom_refs(
    picks: &[(u64, String)],
    ctx: &str,
) -> Result<(ConstraintGeomRef, ConstraintGeomRef), String> {
    let Some((occ_a, ent_a)) = picks.first() else {
        return Err(format!("{ctx}: expected 2 geometry picks, got 0"));
    };
    let Some((occ_b, ent_b)) = picks.get(1) else {
        return Err(format!("{ctx}: expected 2 geometry picks, got 1"));
    };
    Ok((
        ConstraintGeomRef {
            occurrence: *occ_a,
            entity: ent_a.clone(),
        },
        ConstraintGeomRef {
            occurrence: *occ_b,
            entity: ent_b.clone(),
        },
    ))
}

pub(super) fn first_pick_occurrence(picks: &[(u64, String)], ctx: &str) -> Result<u64, String> {
    picks
        .first()
        .map(|(id, _)| *id)
        .filter(|&id| id > 0)
        .ok_or_else(|| format!("{ctx}: expected picked occurrence id > 0, got {picks:?}"))
}

pub(super) fn parse_numeric_id(raw: &str, ctx: &str) -> Result<u64, String> {
    raw.trim()
        .trim_start_matches("doc:")
        .trim_start_matches("occ:")
        .parse::<u64>()
        .map_err(|_| format!("{ctx}: expected numeric id, got {raw:?}"))
}

fn find_control<'a>(spec: &'a PropertyPanelSpec, target: &str) -> Option<&'a PanelControlSpec> {
    spec.sections
        .iter()
        .flat_map(|s| s.controls.iter())
        .find(|c| control_id(c) == target)
}

fn control_id(control: &PanelControlSpec) -> &str {
    match control {
        PanelControlSpec::Selector { id, .. }
        | PanelControlSpec::QuantityInput { id, .. }
        | PanelControlSpec::EnumChoice { id, .. }
        | PanelControlSpec::Toggle { id, .. }
        | PanelControlSpec::TextInput { id, .. } => id.as_str(),
        PanelControlSpec::CustomView { .. } => "",
    }
}

pub(super) fn spec_text(spec: &PropertyPanelSpec, id: &str) -> String {
    match find_control(spec, id) {
        Some(PanelControlSpec::TextInput { value, .. }) => value.clone(),
        _ => String::new(),
    }
}

pub(super) fn spec_choice(spec: &PropertyPanelSpec, id: &str, fallback: &str) -> String {
    match find_control(spec, id) {
        Some(PanelControlSpec::EnumChoice { selected, .. }) => selected.clone(),
        _ => fallback.to_owned(),
    }
}

pub(super) fn spec_toggle(spec: &PropertyPanelSpec, id: &str, fallback: bool) -> bool {
    match find_control(spec, id) {
        Some(PanelControlSpec::Toggle { checked, .. }) => *checked,
        _ => fallback,
    }
}

pub(super) fn spec_scalar_raw(spec: &PropertyPanelSpec, id: &str) -> Result<f64, String> {
    let Some(PanelControlSpec::QuantityInput { expression, .. }) = find_control(spec, id) else {
        return Ok(0.0);
    };
    let s = expression
        .trim()
        .trim_end_matches("deg")
        .trim_end_matches("rad")
        .trim_end_matches("mm")
        .trim_end_matches("cm")
        .trim();
    s.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("{id}: expected finite scalar expression, got {expression:?}"))
}

pub(super) fn spec_scalar_cm(spec: &PropertyPanelSpec, id: &str) -> Result<f64, String> {
    let Some(PanelControlSpec::QuantityInput { expression, .. }) = find_control(spec, id) else {
        return Ok(0.0);
    };
    let raw = spec_scalar_raw(spec, id)?;
    if expression.trim().ends_with("mm") {
        return Ok(raw * 0.1);
    }
    Ok(raw)
}

pub(super) fn spec_qty_expr(spec: &PropertyPanelSpec, id: &str, fallback: &str) -> String {
    match find_control(spec, id) {
        Some(PanelControlSpec::QuantityInput { expression, .. })
            if !expression.trim().is_empty() =>
        {
            expression.clone()
        }
        _ => fallback.to_owned(),
    }
}

pub(super) fn panel_value_string(value: &oblikovati_command_core::PanelValue) -> String {
    use oblikovati_command_core::PanelValue as V;
    match value {
        V::Expression(s) | V::Choice(s) | V::Text(s) => s.clone(),
        V::Quantity(q) => q.value.to_string(),
        V::Toggle(b) => b.to_string(),
        V::Selection(items) => items.join(","),
    }
}

pub(super) fn spec_scalar_deg(spec: &PropertyPanelSpec, id: &str) -> Result<f64, String> {
    let Some(PanelControlSpec::QuantityInput { expression, .. }) = find_control(spec, id) else {
        return Ok(0.0);
    };
    let raw = spec_scalar_raw(spec, id)?;
    if expression.trim().ends_with("rad") {
        return Ok(raw.to_degrees());
    }
    Ok(raw)
}
