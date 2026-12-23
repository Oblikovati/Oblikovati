// SPDX-License-Identifier: GPL-2.0-only
//! Origin row focus is separate from viewport selection (#4140).
use super::*;

#[test]
fn choosing_an_origin_row_moves_its_retained_focus() {
    let state = GuiCommandState::default();
    let mut view = BrowserView::default();
    let mut actions = Vec::new();
    choose_origin_row(&state, &mut view, 4, &mut actions);
    assert_eq!(view.selected_origin_row, Some(4));
    assert_eq!(view.focused_origin_row, Some(4));
    choose_origin_row(&state, &mut view, 6, &mut actions);
    assert_eq!(view.selected_origin_row, Some(6));
    assert_eq!(view.focused_origin_row, Some(6));
    let chosen = |action: &GuiShellAction| match action {
        GuiShellAction::BrowserChoice { choice, .. } => choice.clone(),
        other => panic!("expected a browser choice: {other:?}"),
    };
    use crate::GuiBrowserChoice::{Nothing, Origin};
    use oblikovati_command_core::OriginItem::{CenterPoint, YAxis};
    let choices: Vec<_> = actions.iter().map(chosen).collect();
    assert_eq!(choices, [Origin(YAxis), Origin(CenterPoint)]);
    assert_eq!(chosen(&origin_choice(&state, None)), Nothing);
}

#[test]
fn datum_hover_tracks_work_planes_axes_points_and_deduplicates_actions() {
    use crate::{GuiBrowserChoice, GuiBrowserFeature};
    use oblikovati_foundation::DatumFeatureId as FeatureId;

    let state = GuiCommandState {
        document: Some(3),
        ..Default::default()
    };
    let mut view = BrowserView::default();
    let mut actions = Vec::new();
    let work_plane = GuiBrowserFeature {
        id: FeatureId(11),
        name: "Work Plane1".into(),
        suppressed: false,
        extended: None,
        kind: "Work Plane",
        perf_summary: None,
    };
    let extrude = GuiBrowserFeature {
        id: FeatureId(12),
        name: "Extrude1".into(),
        suppressed: false,
        extended: None,
        kind: "Extrusion",
        perf_summary: None,
    };

    view.begin_frame_hover();
    view.note_feature_hover(true, &extrude);
    assert_eq!(view.hovered_datum_feature, None);
    view.note_feature_hover(true, &work_plane);
    assert_eq!(view.hovered_datum_feature, Some(FeatureId(11)));
    view.flush_hover_actions(&state, &mut actions);
    assert_eq!(
        actions,
        vec![GuiShellAction::BrowserChoice {
            document: 3,
            choice: GuiBrowserChoice::HoverDatumFeature(Some(FeatureId(11))),
        }]
    );

    // Same hover on next frame does not emit a duplicate action.
    actions.clear();
    view.begin_frame_hover();
    view.note_feature_hover(true, &work_plane);
    view.flush_hover_actions(&state, &mut actions);
    assert!(actions.is_empty());

    // Moving off the datum clears hover and emits None once.
    view.begin_frame_hover();
    view.flush_hover_actions(&state, &mut actions);
    assert_eq!(
        actions,
        vec![GuiShellAction::BrowserChoice {
            document: 3,
            choice: GuiBrowserChoice::HoverDatumFeature(None),
        }]
    );
}
