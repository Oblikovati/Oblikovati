// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a break: a new one, or one that the browser opens again (#4434).

use super::{PanelInput, view_changes::target, view_values::view_at};
use crate::{
    model::{DrawingBreakOrientation, DrawingBreakSpec, DrawingBreakStyle, DrawingDocument},
    slices::wire::wire_err,
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

pub(super) fn commit(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let refusal = |cause| wire_err("break", cause);
    let view = match mode {
        ToolLaunchMode::Create => target(doc, input)?,
        ToolLaunchMode::Edit { target_id } => view_at(doc, target_id.raw())?.1.clone(),
    };
    let sheet = doc.active_sheet();
    let spec = spec_of(input, [view.center_x_mm, view.center_y_mm])?;
    let name = view.name.as_str();
    if mode == ToolLaunchMode::Create {
        let added = doc.add_view_break(sheet, name, spec).map_err(refusal)?;
        return Ok(format!("Added {added} to view {name}"));
    }
    let changed = format!("Changed {} of view {name}", spec.name);
    doc.replace_view_break(sheet, name, spec).map_err(refusal)?;
    Ok(changed)
}

fn spec_of(input: &PanelInput, center: [f64; 2]) -> Result<DrawingBreakSpec, DomainError> {
    let is_vertical = input.shown("orientation")? == "Vertical";
    let axis = usize::from(is_vertical);
    let start = input.point("start")?[axis] - center[axis];
    let end = input.point("end")?[axis] - center[axis];
    Ok(DrawingBreakSpec {
        name: input.item_name().to_owned(),
        orientation: if is_vertical {
            DrawingBreakOrientation::Vertical
        } else {
            DrawingBreakOrientation::Horizontal
        },
        propagate_to_parent: input.is_create && input.is_checked("propagate")?,
        ..look_of(input, DrawingBreakSpec::between(start, end))?
    })
}

/// The values of the panel that change only how the lines of a break look.
fn look_of(input: &PanelInput, spec: DrawingBreakSpec) -> Result<DrawingBreakSpec, DomainError> {
    Ok(DrawingBreakSpec {
        style: if input.shown("break_style")? == "Structural" {
            DrawingBreakStyle::Structural
        } else {
            DrawingBreakStyle::Rectangular
        },
        gap_mm: input.length("gap")?,
        display_amplitude: input.number("display", "a number from 0.2 to 2.5")?,
        symbols: input.number("symbols", "1, 2, or 3")?,
        ..spec
    })
}

/// The lines of the break that the open panel makes, across a view with these corners. `at` is the
/// point under the pointer, which is the next end of the removed part.
pub(in crate::slices) fn guide(
    input: &PanelInput,
    corners: [[f64; 2]; 2],
    at: [f64; 2],
) -> Result<Vec<Vec<[f64; 2]>>, DomainError> {
    let axis = usize::from(input.shown("orientation")? == "Vertical");
    // Only the look is of interest, because the removed part has no second end yet.
    let look = look_of(input, DrawingBreakSpec::between(0.0, 0.0))?;
    let ends = input.point("start").into_iter().chain([at]);
    let lines = ends.map(|end| crate::presentation::break_line(&look, axis, end[axis], corners));
    Ok(lines.collect())
}

pub(super) fn values_of(spec: &DrawingBreakSpec, center: [f64; 2]) -> BTreeMap<String, PanelValue> {
    let is_vertical = spec.orientation == DrawingBreakOrientation::Vertical;
    let axis = usize::from(is_vertical);
    // The offset is on both axes, thus the removed part keeps its size when the user turns the break.
    let point = |offset: f64| {
        let at = center.map(|middle| middle + offset);
        PanelValue::Selection(vec![format!("pt2:{},{}", at[0], at[1])])
    };
    let style = match spec.style {
        DrawingBreakStyle::Rectangular => "Rectangular",
        DrawingBreakStyle::Structural => "Structural",
    };
    let turn = ["Horizontal", "Vertical"][axis];
    let values = [
        ("start", point(spec.start_offset_mm)),
        ("end", point(spec.end_offset_mm)),
        ("orientation", PanelValue::Choice(turn.into())),
        ("break_style", PanelValue::Choice(style.into())),
        ("gap", PanelValue::Expression(spec.gap_mm.to_string())),
        (
            "display",
            PanelValue::Expression(spec.display_amplitude.to_string()),
        ),
        ("symbols", PanelValue::Choice(spec.symbols.to_string())),
    ];
    values.map(|(id, value)| (id.to_owned(), value)).into()
}
