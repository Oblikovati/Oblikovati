// SPDX-License-Identifier: GPL-2.0-only
//! Inline editor banner and driven/angular field synchronization for `Sketch3D.Dimension` panels.

use crate::accessible_controls::AccessibleControls as _;
use imgui::Ui;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Dimension};

pub(super) fn validate_and_sync_spec(
    spec: &mut PropertyPanelSpec,
) -> (Option<(&'static str, &'static str)>, Vec<Diagnostic>) {
    let banner = sync_spatial_dimension_spec(spec);
    let diagnostics = spec.validate();
    wrap_driven_spatial_dimension(spec);
    (banner, diagnostics)
}

pub(super) fn footer_height(ui: &Ui, faults: &[Diagnostic]) -> f32 {
    ui.frame_height()
        + 2.0 * ui.clone_style().item_spacing[1]
        + super::diagnostics::diagnostics_height(ui, faults)
}

pub(super) fn draw_dim_banner(ui: &Ui, banner: Option<(&'static str, &'static str)>) {
    if let Some((heading, unit)) = banner {
        ui.plain_text_wrapped(heading);
        ui.plain_text_wrapped(unit);
    }
}

fn sync_spatial_dimension_spec(
    spec: &mut PropertyPanelSpec,
) -> Option<(&'static str, &'static str)> {
    if spec.command_id != "Sketch3D.Dimension" {
        return None;
    }
    let (selected, driven) = spatial_dimension_state(spec);
    update_spatial_dimension_expr(spec, selected >= 2);
    if selected == 0 {
        return None;
    }
    let heading = if driven {
        "Driven Dimension : d0"
    } else {
        "Edit Dimension : d0"
    };
    let unit = if selected >= 2 { "deg" } else { "mm" };
    Some((heading, unit))
}

fn spatial_dimension_state(spec: &PropertyPanelSpec) -> (usize, bool) {
    let mut selected = 0usize;
    let mut driven = false;
    for control in spec.sections.iter().flat_map(|s| &s.controls) {
        match control {
            PanelControlSpec::Selector {
                id, selected_count, ..
            } if id == "entities" => selected = *selected_count,
            PanelControlSpec::Toggle { id, checked, .. } if id == "driven" => driven = *checked,
            _ => {}
        }
    }
    (selected, driven)
}

fn update_spatial_dimension_expr(spec: &mut PropertyPanelSpec, is_angle: bool) {
    for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        update_expr_control(control, is_angle);
    }
}

fn update_expr_control(control: &mut PanelControlSpec, is_angle: bool) {
    if let PanelControlSpec::QuantityInput {
        id,
        dimension,
        expression,
        ..
    } = control
        && id == "expression"
    {
        unwrap_parens(expression);
        if is_angle {
            *dimension = Dimension::Angle;
            if expression.trim() == "25 mm" {
                *expression = "90.00 deg".into();
            }
        }
    }
}

fn unwrap_parens(expression: &mut String) {
    if let Some(inner) = expression
        .trim()
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
    {
        *expression = inner.trim().to_owned();
    }
}

fn wrap_driven_spatial_dimension(spec: &mut PropertyPanelSpec) {
    if spec.command_id != "Sketch3D.Dimension" || !spatial_dimension_state(spec).1 {
        return;
    }
    for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::QuantityInput { id, expression, .. } = control
            && id == "expression"
            && !expression.trim().starts_with('(')
        {
            *expression = format!("({})", expression.trim());
        }
    }
}
