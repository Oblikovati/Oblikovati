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

/// The matrix after a turn by `angle` (radians) about the Z direction of the assembly. The turn
/// goes through the origin of the component, thus the component stays at its position.
pub(super) fn turned_about_z(present: &Matrix, angle: f64) -> Matrix {
    let (sin, cos) = angle.sin_cos();
    let mut turned = *present;
    for column in 0..3 {
        let (x, y) = (present.cells[column], present.cells[4 + column]);
        turned.cells[column] = cos * x - sin * y;
        turned.cells[4 + column] = sin * x + cos * y;
    }
    turned
}

/// The number of a selected component, such as 2 for `occurrence/2`.
pub(super) fn component_number(item: &str) -> Result<u64, String> {
    let number = item.strip_prefix("occurrence/");
    number
        .and_then(|number| number.parse().ok())
        .ok_or_else(|| format!("selected component {item:?}: expected \"occurrence/<number>\""))
}

/// The wire reference of a selected face, edge, or origin plane.
pub(super) fn geometry_ref(item: &str) -> Result<ConstraintGeomRef, String> {
    if let Some(plane) = item.strip_prefix("origin/plane/") {
        let entity = format!("{} Plane", plane.to_uppercase());
        return Ok(ConstraintGeomRef {
            occurrence: 0,
            entity,
        });
    }
    let refusal = || {
        format!(
            "selected geometry {item:?}: expected a face or an edge of a component that is \
             directly in this assembly, because the API has no path into a subassembly"
        )
    };
    let place = item.strip_prefix("occurrence/").ok_or_else(refusal)?;
    let (occurrence, geometry) = place.split_once('/').ok_or_else(refusal)?;
    let (_, key) = geometry.split_once(':').ok_or_else(refusal)?;
    let occurrence = occurrence.parse().map_err(|_| refusal())?;
    let entity = key.to_owned();
    if geometry.contains('/') {
        return Err(refusal());
    }
    Ok(ConstraintGeomRef { occurrence, entity })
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
            angle: 45.0_f64.to_radians(),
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
