// SPDX-License-Identifier: GPL-2.0-only
//! The view shows the feature of the open panel before OK (#4432).

use super::part_panel_picks_tests::{frame, runtime_over_box};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_SKETCH_EDIT};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::{MemoryDocumentFiles, WorkspaceDisplaySnapshot};
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    let event = PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
    settle(rt);
}

/// A preview waits as long as the one before it was slow.
pub(in crate::runtime) fn settle(rt: &mut Runtime) {
    let done = std::time::Instant::now() + std::time::Duration::from_secs(20);
    frame(rt);
    while rt.frame.feature_preview.is_waiting() {
        assert!(std::time::Instant::now() < done, "the preview never came");
        frame(rt);
    }
}

fn top_face(rt: &mut Runtime) -> PanelValue {
    super::part_panel_picks_tests::click_at(rt, [1.0, 0.5]);
    let tool = rt.workspace().repl().active_tool().expect("tool");
    tool.commit_values()["remove_faces"].clone()
}

#[test]
fn a_panel_shows_its_feature_in_the_view_before_ok() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    let accepted = rt.current_scene().clone();
    rt.start_command("Part.Shell").unwrap();
    settle(&mut rt);
    assert_eq!(*rt.current_scene(), accepted, "no face is selected");
    let face = top_face(&mut rt);
    assert_eq!(face, PanelValue::Selection(vec![only_item(&face)]));
    settle(&mut rt);
    let thin = rt.current_scene().clone();
    assert_ne!(thin, accepted, "{}", rt.status_message);
    let thickness = PanelValue::Expression("1 mm".into());
    change(&mut rt, "thickness", thickness);
    assert_ne!(*rt.current_scene(), thin);
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    assert_eq!(part.document().features().features().len(), 1);
}

#[test]
fn a_cancelled_or_wrong_panel_gives_the_accepted_model_again() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    let accepted = rt.current_scene().clone();
    rt.start_command("Part.Shell").unwrap();
    top_face(&mut rt);
    settle(&mut rt);
    let valid_preview = rt.current_scene().clone();
    assert_ne!(valid_preview, accepted);
    // An out-of-range quantity keeps the preceding valid preview visible (#4432, revolve-03).
    change(&mut rt, "thickness", PanelValue::Expression("0 mm".into()));
    let mut kept = rt.current_scene().clone();
    let dotted = std::mem::take(&mut kept.dotted_faces);
    assert_eq!(
        kept, valid_preview,
        "refused quantity keeps preceding preview"
    );
    assert!(!dotted.is_empty(), "the old shape has dotted edges (#4405)");
    change(&mut rt, "thickness", PanelValue::Expression("2 mm".into()));
    assert!(rt.current_scene().dotted_faces.is_empty());
    // Clearing the required selector removes the preview.
    change(&mut rt, "remove_faces", PanelValue::Selection(Vec::new()));
    assert_eq!(*rt.current_scene(), accepted, "missing face has no preview");
    top_face(&mut rt);
    change(&mut rt, "thickness", PanelValue::Expression("1 mm".into()));
    assert_ne!(*rt.current_scene(), accepted);
    let cancel = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Cancel);
    rt.handle_gui_event(&cancel);
    settle(&mut rt);
    assert_eq!(*rt.current_scene(), accepted);
}

#[test]
fn escape_from_advanced_settings_menu_cancels_part_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.open_part_panel(
        oblikovati_gui::PartPanelKind::Revolve,
        oblikovati_command_core::ToolLaunchMode::Create,
    );
    assert_eq!(
        rt.active_part_panel(),
        Some(oblikovati_gui::PartPanelKind::Revolve)
    );
    rt.frame.popup_open = true;
    rt.frame
        .accessible_widgets
        .push(oblikovati_gui::GuiAccessibleWidget {
            role: oblikovati_gui::GuiAccessibleRole::Button,
            label: "Hide Presets".into(),
            bounds: [0.0, 0.0, 120.0, 24.0],
            enabled: true,
            focused: false,
            checked: Some(false),
            value: None,
        });
    assert!(rt.route_physical_key(
        oblikovati_viewport::ViewportPhysicalKey::Escape,
        oblikovati_viewport::ViewportModifiers::default(),
        true,
    ));
    assert!(rt.active_part_panel().is_none());
    assert!(!rt.shell.property_panel().is_open());
}

#[test]
fn picking_origin_plane_for_revolve_profile_in_empty_part_starts_sketch() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.start_command("File.NewPart").unwrap();
    rt.open_part_panel(
        oblikovati_gui::PartPanelKind::Revolve,
        oblikovati_command_core::ToolLaunchMode::Create,
    );
    rt.offer_row_to_panel("origin/plane/xy").unwrap();
    assert!(rt.active_sketch().is_some(), "expected sketch creation");
    assert!(rt.active_part_panel().is_none());
    rt.handle_shell_action(&oblikovati_gui::GuiShellAction::FinishSketch);
    assert_eq!(
        rt.active_part_panel(),
        Some(oblikovati_gui::PartPanelKind::Revolve)
    );
}

/// Finish Sketch closed the Extrude panel that waited for the profile (extrusion-02, #4432).
#[test]
fn a_panel_that_waits_for_the_open_sketch_continues_after_finish_sketch() {
    let _guard = super::lock_gui_runtime();
    let mut rt = super::part_panel_picks_tests::runtime_over_rectangle();
    let edit = json!({"sketchIndex": 0});
    super::call_wire(&mut rt, METHOD_SKETCH_EDIT, edit);
    settle(&mut rt);
    let extrude = oblikovati_gui::PartPanelKind::Extrude;
    rt.open_part_panel(extrude, oblikovati_command_core::ToolLaunchMode::Create);
    assert!(rt.active_sketch().is_some(), "the sketch is still open");
    rt.handle_shell_action(&oblikovati_gui::GuiShellAction::FinishSketch);
    assert_eq!(rt.active_part_panel(), Some(extrude));
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    let profiles = tool.commit_values().remove("profiles");
    let profile = only_item(&profiles.expect("a profile"));
    assert!(profile.starts_with("sketch:"), "{profile}");
}

/// OK stayed enabled for values that make no feature, and only the status bar had the reason (#4432).
#[test]
fn a_panel_with_refused_values_stops_ok_and_tells_the_reason() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Surface.BoundaryPatch").unwrap();
    change(&mut rt, "automaticEdgeChain", PanelValue::Toggle(false));
    let selected = |curves: &[String]| PanelValue::Selection(curves.to_vec());
    let lines = box_curves(&rt);
    change(&mut rt, "edges", selected(&lines[..1]));
    let refusal = refusal_of(&rt).expect("one side of the rectangle is no boundary");
    assert!(refusal.contains("closed loop"), "{refusal}");
    change(&mut rt, "edges", selected(&lines));
    assert_eq!(refusal_of(&rt), None);
}

/// The Preview box does not change which values make a feature.
#[test]
fn a_panel_without_a_preview_also_stops_ok() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Surface.BoundaryPatch").unwrap();
    change(&mut rt, "automaticEdgeChain", PanelValue::Toggle(false));
    settle(&mut rt);
    super::ribbon_area_tests::click_on(&mut rt, "Preview");
    settle(&mut rt);
    assert!(!rt.shell.property_panel().shows_preview());
    let line = box_curves(&rt).remove(0);
    change(&mut rt, "edges", PanelValue::Selection(vec![line]));
    assert!(refusal_of(&rt).is_some());
}

fn refusal_of(rt: &Runtime) -> Option<String> {
    let spec = rt.shell.property_panel().active_spec().expect("a panel");
    let refused = spec
        .diagnostics
        .iter()
        .find(|told| told.code == "panel.refused");
    assert_eq!(refused.is_some(), !spec.is_valid(), "{:?}", spec.validate());
    refused.map(|told| told.message.clone())
}

/// The lines of the sketch below the box.
fn box_curves(rt: &Runtime) -> Vec<String> {
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let sketch = &part.document().sketches().sketches()[0];
    let item = |line: u64| format!("sketch:{}/entity/{line}", sketch.id().0);
    let lines = sketch.geometry().lines().iter();
    lines.map(|line| item(line.id.0)).collect()
}

fn only_item(value: &PanelValue) -> String {
    match value {
        PanelValue::Selection(items) if items.len() == 1 => items[0].clone(),
        other => panic!("one face expected, got {other:?}"),
    }
}

/// The panel of an existing feature had no preview, and a click on the model did not go to it.
#[test]
fn the_panel_of_an_existing_feature_takes_clicks_and_has_a_preview() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Part.Shell").unwrap();
    top_face(&mut rt);
    rt.commit_part_panel(false).unwrap();
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let shell = part.document().features().features().last().unwrap().id();
    let shell = oblikovati_foundation::FeatureId::new(shell.0).unwrap();
    rt.open_feature_edit(shell).unwrap();
    settle(&mut rt);
    let accepted = rt.current_scene().clone();
    change(&mut rt, "thickness", PanelValue::Expression("1 mm".into()));
    assert_ne!(*rt.current_scene(), accepted, "{}", rt.status_message);
    let activate = PropertyPanelEvent::SelectorActivated {
        field_id: "override_faces".into(),
        kind: oblikovati_command_core::SelectorKind::Face,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(activate));
    super::part_panel_picks_tests::click_at(&mut rt, [1.0, 0.5]);
    let tool = rt.workspace().repl().active_tool().expect("tool");
    only_item(&tool.commit_values()["override_faces"]);
}

/// The panel of a feature that did not change yet showed the model without a mark (#4425).
#[test]
fn an_edit_without_a_change_shows_the_faces_of_the_feature() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let solid = part.document().features().features().last().unwrap().id();
    let solid = oblikovati_foundation::FeatureId::new(solid.0).unwrap();
    settle(&mut rt);
    let accepted = rt.current_scene().clone();
    rt.open_feature_edit(solid).unwrap();
    settle(&mut rt);
    assert_ne!(*rt.current_scene(), accepted, "{}", rt.status_message);
    let cancel = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Cancel);
    rt.handle_gui_event(&cancel);
    settle(&mut rt);
    assert_eq!(*rt.current_scene(), accepted);
}

/// The scenarios accept a pattern with Enter in the field of its count (#4432).
#[test]
fn enter_in_a_field_makes_the_feature_of_the_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Part.Shell").unwrap();
    top_face(&mut rt);
    let confirm = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Confirm);
    rt.handle_gui_event(&confirm);
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let features = part.document().features().features();
    assert_eq!(features.len(), 2, "{}", rt.status_message);
    assert!(rt.active_part_panel().is_none(), "the panel closes");
}

/// The kernel names the edge that a round cannot follow. The field and the view show it in red, and
/// a size that fits removes the marks (#4405, round-21).
#[test]
fn an_edge_that_stops_a_round_is_red_until_the_radius_fits() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("Modify.Fillet").unwrap();
    change(&mut rt, "select", PanelValue::Choice("Feature".into()));
    super::part_panel_picks_tests::click_at(&mut rt, [1.0, 0.5]);
    let tool = rt.workspace().repl().active_tool().expect("tool");
    let PanelValue::Selection(edges) = tool.commit_values()["edges"].clone() else {
        panic!("expected the edges of the box");
    };
    let edge = edges[0].clone();
    change(&mut rt, "edges", PanelValue::Selection(vec![edge.clone()]));
    change(&mut rt, "radius", PanelValue::Expression("90 mm".into()));
    assert_eq!(rt.defective_items(), [edge], "{}", rt.status_message);
    assert_eq!(red_fields(&rt), ["edges"]);
    assert!(has_red_line(&mut rt));
    change(&mut rt, "radius", PanelValue::Expression("1 mm".into()));
    assert!(rt.defective_items().is_empty(), "{}", rt.status_message);
    assert!(red_fields(&rt).is_empty() && !has_red_line(&mut rt));
}

/// Only the faces of a feature that fails are an old shape (#4405).
#[test]
fn the_faces_of_a_failed_feature_have_dotted_edges() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    let snapshot = rt.workspace.active_display_snapshot().unwrap();
    let mut snapshot = snapshot.expect("a part");
    let dotted = |snapshot: &WorkspaceDisplaySnapshot| {
        super::super::scene_upload::build_viewport_scene(snapshot).dotted_faces
    };
    assert!(dotted(&snapshot).is_empty());
    let owner = snapshot.faces[0].feature_id;
    let mut rows = snapshot.browser_features.iter_mut();
    rows.find(|row| row.id == owner).unwrap().healthy = false;
    assert_eq!(dotted(&snapshot).len(), snapshot.faces.len());
}

fn red_fields(rt: &Runtime) -> Vec<String> {
    let spec = rt.shell.property_panel().active_spec().expect("a panel");
    spec.refused_fields.iter().cloned().collect()
}

fn has_red_line(rt: &mut Runtime) -> bool {
    rt.frame.work_overlay = Default::default();
    let overlay = rt.take_work_overlay().expect("a new overlay");
    let is_red = |line: &oblikovati_viewport::ViewportDatumAxis| {
        line.color.r > 0.9 && line.color.g < 0.2 && line.color.b < 0.2
    };
    overlay.lines.iter().any(is_red)
}

/// Scenario sketch-driven-pattern-04: the occurrences have the names of their source, thus the
/// preview showed no face of an unchanged pattern.
#[test]
fn an_edit_without_a_change_shows_the_occurrences_of_a_pattern() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    let source = rt.workspace().active_document().unwrap().as_part().unwrap();
    let source = source.document().features().features()[0].name().to_owned();
    let pattern = json!({"kind": "patternRectangular", "args": {"sourceFeatures": [source],
        "countX": 2, "countY": 1, "stepX": [1.0, 0.0, 0.0], "stepY": [0.0, 1.0, 0.0]}});
    super::call_wire(&mut rt, METHOD_FEATURES_ADD, pattern);
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let pattern = part.document().features().features().last().unwrap().id();
    let pattern = oblikovati_foundation::FeatureId::new(pattern.0).unwrap();
    rt.open_feature_edit(pattern).unwrap();
    settle(&mut rt);
    let shown = rt.workspace.feature_preview().unwrap().expect("a preview");
    let mut faces = shown.faces.iter();
    let is_marked = faces.any(WorkspaceDisplaySnapshot::is_changed_face);
    assert!(is_marked, "{} faces without a mark", shown.faces.len());
}
