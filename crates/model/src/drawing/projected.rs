// SPDX-License-Identifier: GPL-2.0-only
//! Alignment mutations and unit tests for projected drawing views.
use crate::drawing::{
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
mod tests {
    use crate::drawing::{
        DrawingBaseViewDefinition, DrawingDocument, ProjectedDirection, projected_orientation,
    };
    use oblikovati_api::types::{
        BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_TOP, DRAFTING_ANSI, DRAFTING_ISO,
    };

    #[test]
    fn break_and_restore_vertical_alignment_toggles_label_and_callout() {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        let base =
            DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 1., [150., 120.]).unwrap();
        let child = DrawingBaseViewDefinition::new_projected(
            "VIEW:2",
            "VIEW:1",
            BASE_VIEW_TOP,
            1.,
            [175., 200.],
        )
        .unwrap();
        doc.add_base_view_definition(0, base).unwrap();
        doc.add_base_view_definition(0, child).unwrap();

        doc.set_projected_view_alignment(0, "VIEW:2", true, "break", None)
            .unwrap();
        let v = &doc.sheets()[0].views[1];
        assert!(v.alignment_broken);
        assert_eq!(v.alignment_callout.as_deref(), Some("A"));
        assert!(v.show_label());
        assert_eq!(v.label(), "VIEW A-A  SCALE 1:1");

        doc.set_projected_view_alignment(0, "VIEW:2", false, "vertical", Some("VIEW:1"))
            .unwrap();
        let v = &doc.sheets()[0].views[1];
        assert!(!v.alignment_broken);
        assert!(!v.show_label());
        assert_eq!(v.label(), "");
        assert!((v.center_x_mm - 150.).abs() < 1e-6);
    }

    #[test]
    fn diagonal_direction_projects_to_isometric_orientation() {
        assert_eq!(
            ProjectedDirection::from_offset([100., 100.], [180., 30.]),
            ProjectedDirection::Diagonal
        );
        assert_eq!(
            projected_orientation(BASE_VIEW_FRONT, ProjectedDirection::Diagonal, DRAFTING_ISO),
            BASE_VIEW_ISO
        );
        assert_eq!(
            projected_orientation(BASE_VIEW_FRONT, ProjectedDirection::Diagonal, DRAFTING_ANSI),
            BASE_VIEW_ISO
        );
    }
}
