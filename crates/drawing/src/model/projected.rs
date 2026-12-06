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
    let index = target
        .views
        .iter()
        .position(|v| v.name == view_name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {view_name:?}: expected a view on sheet {:?}",
                target.name
            ))
        })?;
    if target.views[index].kind != DRAWING_VIEW_PROJECTED {
        return Err(DrawingError(format!(
            "drawing view {view_name:?}: expected a projected view"
        )));
    }
    if broken {
        let callout = target.views[index]
            .alignment_callout
            .clone()
            .unwrap_or_else(|| next_alignment_callout(&target.views));
        target.views[index].alignment_broken = true;
        target.views[index].alignment_callout = Some(callout);
        target.views[index].set_label(DrawingViewLabelEdit {
            show_label: Some(true),
            ..Default::default()
        })?;
        return Ok(());
    }
    let parent_name = base_view
        .map(str::to_owned)
        .or_else(|| target.views[index].parent_view.clone())
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {view_name:?}: expected a parent base view for alignment"
            ))
        })?;
    let parent_idx = target
        .views
        .iter()
        .position(|v| v.name == parent_name)
        .ok_or_else(|| {
            DrawingError(format!(
                "drawing view {parent_name:?}: expected a view on sheet {:?}",
                target.name
            ))
        })?;
    let [px, py] = [
        target.views[parent_idx].center_x_mm,
        target.views[parent_idx].center_y_mm,
    ];
    target.views[index].alignment_broken = false;
    match mode {
        "vertical" => target.views[index].center_x_mm = px,
        "horizontal" => target.views[index].center_y_mm = py,
        _ => {}
    }
    target.views[index].set_label(DrawingViewLabelEdit {
        show_label: Some(false),
        ..Default::default()
    })?;
    Ok(())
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
