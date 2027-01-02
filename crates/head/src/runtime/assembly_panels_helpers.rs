// SPDX-License-Identifier: GPL-2.0-only
//! Pure control-reading and geometry-reference helpers for [`super::assembly_panels_commit`] (#4302).

use oblikovati_api::{
    types::{
        ENVELOPE_PER_PART, ENVELOPE_WHOLE, Matrix, REMOVE_NONE, REMOVE_SMALL_PARTS,
        ShrinkwrapEnvelopeStyle, ShrinkwrapRemoveStyle,
    },
    wire::ConstraintGeomRef,
};
use oblikovati_command_core::{
    ComponentItem, ModelItem, PanelControlSpec, PropertyPanelSpec, WorkFeatureKind,
};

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
    ModelItem::of(item)
        .whole_component()
        .ok_or_else(|| format!("selected component {item:?}: expected \"occurrence/<number>\""))
}

/// The wire reference of a selected face, edge, or origin plane.
pub(super) fn geometry_ref(item: &str) -> Result<ConstraintGeomRef, String> {
    let read = ModelItem::of(item);
    let (occurrence, entity) = match &read {
        ModelItem::Origin(plane) if read.datum_kind() == Some(WorkFeatureKind::Plane) => {
            (0, plane.label())
        }
        ModelItem::Component(path, Some(ComponentItem::Geometry(geom))) if path.len() == 1 => {
            (path[0], geom.key)
        }
        _ => return Err(unexpected_geometry_ref(item)),
    };
    Ok(ConstraintGeomRef {
        occurrence,
        entity: entity.to_owned(),
    })
}

fn unexpected_geometry_ref(item: &str) -> String {
    format!(
        "selected geometry {item:?}: expected a face or an edge of a component that is \
         directly in this assembly, because the API has no path into a subassembly"
    )
}

/// Shrinkwrap `style` choice to the wire envelope style.
pub(super) fn shrinkwrap_envelope_style(style: &str) -> ShrinkwrapEnvelopeStyle {
    if style == "Maintain Each Solid" {
        ENVELOPE_PER_PART
    } else {
        ENVELOPE_WHOLE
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

fn find_control<'a>(spec: &'a PropertyPanelSpec, target: &str) -> Option<&'a PanelControlSpec> {
    spec.sections
        .iter()
        .flat_map(|s| s.controls.iter())
        .find(|c| c.id() == target)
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
