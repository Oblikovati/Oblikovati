// SPDX-License-Identifier: GPL-2.0-only
//! The view that a panel changes, and the panel of a slice (#4399, #4434).

use super::{PanelInput, Values, view_values::view_at};
use crate::{
    model::{DrawingBaseViewDefinition, DrawingDocument, DrawingSliceSpec, are_related_views},
    slices::{
        view_sketches::sketch_of,
        wire::{find_view, wire_err},
    },
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::DomainError;

/// The view that the user clicked, or the view of the change that the browser opened.
pub(super) fn changed_view(
    doc: &DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<DrawingBaseViewDefinition, DomainError> {
    match mode {
        ToolLaunchMode::Create => find_view(doc, doc.active_sheet(), input.view("view")?).cloned(),
        ToolLaunchMode::Edit { target_id } => Ok(view_at(doc, target_id.raw())?.1.clone()),
    }
}

pub(super) fn commit_slice(
    doc: &mut DrawingDocument,
    input: &PanelInput,
    mode: ToolLaunchMode,
) -> Result<String, DomainError> {
    let view = changed_view(doc, input, mode)?;
    let spec = slice_of(doc, input, &view)?;
    let (sheet, name) = (doc.active_sheet(), view.name.as_str());
    let refusal = |cause| wire_err("slice", cause);
    if mode == ToolLaunchMode::Create {
        let added = doc.add_view_slice(sheet, name, spec).map_err(refusal)?;
        return Ok(format!("Added {added} to view {name}"));
    }
    let changed = format!("Changed {} of view {name}", spec.name);
    doc.replace_view_slice(sheet, name, spec).map_err(refusal)?;
    Ok(changed)
}

fn slice_of(
    doc: &DrawingDocument,
    input: &PanelInput,
    view: &DrawingBaseViewDefinition,
) -> Result<DrawingSliceSpec, DomainError> {
    let (source, sketch) = input.sketch("line_sketch")?;
    let sheet = doc.active_sheet();
    let line = resolve_slice_line(doc, sheet, view, source, sketch)?;
    Ok(DrawingSliceSpec {
        name: input.item_name().to_owned(),
        source_view: source.to_owned(),
        source_sketch: sketch.to_owned(),
        slice_line_mm: line,
        slice_whole_part: input.is_checked("whole_part")?,
    })
}

fn resolve_slice_line(
    doc: &DrawingDocument,
    sheet: usize,
    view: &DrawingBaseViewDefinition,
    source: &str,
    sketch: &str,
) -> Result<[[f64; 2]; 2], DomainError> {
    if !are_related_views(&doc.sheets()[sheet].views, &view.name, source) {
        return Err(unrelated_slice_err(&view.name, source));
    }
    let drawn = sketch_of(find_view(doc, sheet, source)?, sketch)?;
    drawn
        .only_line()
        .ok_or_else(|| slice_curve_count_err(sketch, drawn.entities.len()))
}

fn unrelated_slice_err(view_name: &str, source: &str) -> DomainError {
    wire_err(
        "sliceSource",
        format!("a sketch of a view in line with {view_name:?}, got {source:?}"),
    )
}

fn slice_curve_count_err(sketch: &str, count: usize) -> DomainError {
    wire_err(
        "sliceSource",
        format!("one line in sketch {sketch:?}, got {count} curves"),
    )
}

pub(super) fn auxiliary_edge_and_side(
    parent: &DrawingBaseViewDefinition,
    line: [[f64; 2]; 2],
    at: [f64; 2],
    is_third_angle: bool,
) -> ([f64; 2], f64) {
    let edge = ordered_edge_vector(line);
    let to_view = [at[0] - parent.center_x_mm, at[1] - parent.center_y_mm];
    let left_of_edge = edge[0] * to_view[1] - edge[1] * to_view[0];
    let side = if (left_of_edge < 0.0) == is_third_angle {
        -1.0
    } else {
        1.0
    };
    (edge, side)
}

fn ordered_edge_vector([a, b]: [[f64; 2]; 2]) -> [f64; 2] {
    let [a, b] = if (b[0], b[1]) < (a[0], a[1]) {
        [b, a]
    } else {
        [a, b]
    };
    [b[0] - a[0], b[1] - a[1]]
}

pub(super) fn kept_stepped_line(
    view: &DrawingBaseViewDefinition,
    start: [f64; 2],
    end: [f64; 2],
) -> Option<Vec<[f64; 2]>> {
    view.section
        .iter()
        .map(|section| &section.line_points_mm)
        .filter(|line| line.len() > 2)
        .find(|line| line[0] == start && line[line.len() - 1] == end)
        .cloned()
}

pub(super) fn values_of(spec: &DrawingSliceSpec) -> Values {
    let sketch = format!("sketch:{}/{}", spec.source_view, spec.source_sketch);
    Values::from([
        ("line_sketch".into(), PanelValue::Selection(vec![sketch])),
        (
            "whole_part".into(),
            PanelValue::Toggle(spec.slice_whole_part),
        ),
    ])
}
