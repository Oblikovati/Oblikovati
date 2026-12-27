// SPDX-License-Identifier: GPL-2.0-only
//! Alignment mutations and unit tests for projected drawing views.
use crate::model::{
    DrawingBaseViewDefinition, DrawingError, DrawingSheetRecipe, DrawingViewLabelEdit,
};
use oblikovati_api::types::DRAWING_VIEW_PROJECTED;

pub(super) fn set_projected_view_alignment(
    target: &mut DrawingSheetRecipe,
    view_name: &str,
    broken: bool,
    mode: &str,
    base_view: Option<&str>,
) -> Result<(), DrawingError> {
    let index = find_view(target, view_name)?;
    if target.views[index].kind != DRAWING_VIEW_PROJECTED {
        return Err(DrawingError(format!(
            "drawing view {view_name:?}: expected a projected view"
        )));
    }
    if broken {
        return break_alignment(target, index);
    }
    restore_alignment(target, index, view_name, mode, base_view)
}

fn find_view(target: &DrawingSheetRecipe, view_name: &str) -> Result<usize, DrawingError> {
    target
        .views
        .iter()
        .position(|v| v.name == view_name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {view_name:?}: expected a view on sheet {:?}",
                target.name
            ))
        })
}

fn break_alignment(target: &mut DrawingSheetRecipe, index: usize) -> Result<(), DrawingError> {
    let callout = target.views[index]
        .alignment_callout
        .clone()
        .unwrap_or_else(|| next_alignment_callout(&target.views));
    let view = &mut target.views[index];
    view.alignment_broken = true;
    view.alignment_callout = Some(callout);
    view.set_label(DrawingViewLabelEdit {
        show_label: Some(true),
        ..Default::default()
    })
}

fn restore_alignment(
    target: &mut DrawingSheetRecipe,
    index: usize,
    view_name: &str,
    mode: &str,
    base_view: Option<&str>,
) -> Result<(), DrawingError> {
    let parent_name = base_view
        .map(str::to_owned)
        .or_else(|| target.views[index].parent_view.clone())
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {view_name:?}: expected a parent base view for alignment"
            ))
        })?;
    let parent_idx = find_view(target, &parent_name)?;
    let [px, py] = [
        target.views[parent_idx].center_x_mm,
        target.views[parent_idx].center_y_mm,
    ];
    let view = &mut target.views[index];
    view.alignment_broken = false;
    match mode {
        "vertical" => view.center_x_mm = px,
        "horizontal" => view.center_y_mm = py,
        _ => {}
    }
    view.set_label(DrawingViewLabelEdit {
        show_label: Some(false),
        ..Default::default()
    })
}

fn next_alignment_callout(views: &[DrawingBaseViewDefinition]) -> String {
    for letter in b'A'..=b'Z' {
        let candidate = (letter as char).to_string();
        if !views
            .iter()
            .any(|v| v.alignment_callout.as_deref() == Some(candidate.as_str()))
        {
            return candidate;
        }
    }
    "A".into()
}

#[cfg(test)]
#[path = "projected_tests.rs"]
mod tests;
