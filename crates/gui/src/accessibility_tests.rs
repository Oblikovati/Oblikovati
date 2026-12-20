// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiCommandState, GuiFrameEngine, GuiFrameRequest};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

#[test]
fn frame_emits_real_bounds_for_ribbon_tabs_status_and_property_panel() {
    let _lease = crate::test_context::acquire();
    let mut engine = GuiFrameEngine::new().expect("gui engine");
    let mut spec = PropertyPanelSpec::new("Part.Extrude", "Extrude");
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: "Shape".into(),
        collapsed: false,
        controls: vec![PanelControlSpec::QuantityInput {
            id: "distance".into(),
            label: "Distance".into(),
            dimension: Dimension::Length,
            expression: "10 mm".into(),
            parameter_menu: false,
        }],
    });
    engine.open_property_panel(spec);
    let mut commands = GuiCommandState::default();
    commands.documents.push(oblikovati_api::wire::DocumentInfo {
        id: 1,
        name: "Part1.opd".into(),
        type_: "Part".into(),
        sub_type: String::new(),
        active: true,
        visible: true,
        dirty: false,
        express: false,
    });
    commands.document = Some(1);
    let request = GuiFrameRequest {
        extent: [1280, 800],
        events: Vec::new(),
        commands,
        status: Some("Ready".into()),
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    let _ = engine.frame(&request).expect("warm-up frame");
    let output = engine.frame(&request).expect("second frame");
    let widgets = &output.accessible_widgets;
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::Toolbar && w.label == "Ribbon"),
        "expected Ribbon toolbar widget, got {widgets:?}"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::Tab && w.label == "Part1.opd"),
        "expected Part1.opd tab widget"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::StatusBar && w.label == "Ready"),
        "expected Ready status bar widget"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::Dialog && w.label == "Extrude"),
        "expected Extrude dialog widget"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::Button && w.label == "OK"),
        "expected OK button widget"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::Button && w.label == "Cancel"),
        "expected Cancel button widget"
    );
    for widget in widgets {
        assert!(
            widget.bounds[2] > widget.bounds[0] && widget.bounds[3] > widget.bounds[1],
            "expected positive bounds for {widget:?}"
        );
    }
}

fn drawing_frame_request(events: Vec<crate::GuiInputEvent>) -> GuiFrameRequest {
    let mut commands = GuiCommandState::default();
    commands.documents.push(oblikovati_api::wire::DocumentInfo {
        id: 1,
        name: "Drawing1.odd".into(),
        type_: "Drawing".into(),
        sub_type: String::new(),
        active: true,
        visible: true,
        dirty: false,
        express: false,
    });
    commands.document = Some(1);
    commands.document_type = Some(oblikovati_api::types::DOCUMENT_DRAWING);
    commands.browser = Some(crate::GuiModelBrowser {
        name: "Drawing1.odd".into(),
        kind: crate::GuiBrowserKind::Drawing,
        ..Default::default()
    });
    commands
        .drawing_documents
        .insert(1, oblikovati_model::drawing::DrawingDocument::new());
    GuiFrameRequest {
        extent: [1280, 800],
        events,
        commands,
        status: Some("Select first rectangle corner".into()),
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    }
}

fn click_bounds(engine: &mut GuiFrameEngine, bounds: [f32; 4], button: crate::GuiPointerButton) {
    let center = [(bounds[0] + bounds[2]) * 0.5, (bounds[1] + bounds[3]) * 0.5];
    let _ = engine
        .frame(&drawing_frame_request(vec![
            crate::GuiInputEvent::PointerMoved(center),
            crate::GuiInputEvent::PointerButton {
                button,
                pressed: true,
            },
        ]))
        .expect("press");
    let _ = engine
        .frame(&drawing_frame_request(vec![
            crate::GuiInputEvent::PointerButton {
                button,
                pressed: false,
            },
        ]))
        .expect("release");
}

#[test]
fn drawing_sheet_context_menu_and_edit_sheet_dialog_emit_accessible_widgets() {
    let _lease = crate::test_context::acquire();
    let mut engine = GuiFrameEngine::new().expect("gui engine");
    let _ = engine
        .frame(&drawing_frame_request(Vec::new()))
        .expect("f1");
    let out = engine
        .frame(&drawing_frame_request(Vec::new()))
        .expect("f2");
    assert!(out.accessible_widgets.iter().any(|w| {
        w.role == GuiAccessibleRole::StatusBar && w.label == "Select first rectangle corner"
    }));
    let sheet = out
        .accessible_widgets
        .iter()
        .find(|w| w.role == GuiAccessibleRole::TreeItem && w.label.starts_with("Sheet:1"))
        .expect("Sheet:1 tree item");
    click_bounds(&mut engine, sheet.bounds, crate::GuiPointerButton::Right);
    let menu = engine
        .frame(&drawing_frame_request(Vec::new()))
        .expect("f4");
    for (label, expected_enabled) in [
        ("Copy", true),
        ("Delete", false),
        ("Previous Sheet", false),
        ("Next Sheet", false),
        ("Activate", false),
        ("Base View", true),
        ("Create Sheet Format", true),
        ("Edit Sheet", true),
        ("Expand All Children", true),
        ("Collapse All Children", true),
    ] {
        let item = menu
            .accessible_widgets
            .iter()
            .find(|w| w.role == GuiAccessibleRole::ListItem && w.label == label)
            .unwrap_or_else(|| panic!("expected menu item {label}"));
        assert_eq!(
            item.enabled, expected_enabled,
            "enabled mismatch for {label}"
        );
    }
    let edit_item = menu
        .accessible_widgets
        .iter()
        .find(|w| w.role == GuiAccessibleRole::ListItem && w.label == "Edit Sheet")
        .expect("Edit Sheet menu item");
    click_bounds(&mut engine, edit_item.bounds, crate::GuiPointerButton::Left);
    let _ = engine
        .frame(&drawing_frame_request(Vec::new()))
        .expect("f6");
    let dlg = engine
        .frame(&drawing_frame_request(Vec::new()))
        .expect("f7");
    for (role, label) in [
        (GuiAccessibleRole::Dialog, "Edit Sheet"),
        (GuiAccessibleRole::TextInput, "Name"),
        (GuiAccessibleRole::CheckBox, "Exclude from count"),
        (GuiAccessibleRole::Button, "OK"),
        (GuiAccessibleRole::Button, "Cancel"),
    ] {
        assert!(
            dlg.accessible_widgets
                .iter()
                .any(|w| w.role == role && w.label == label && w.enabled),
            "expected {role:?} {label} in Edit Sheet dialog"
        );
    }
}

#[test]
fn push_or_refresh_widget_merges_only_an_identical_consecutive_item() {
    let ok = |enabled: bool| GuiAccessibleWidget {
        role: GuiAccessibleRole::Button,
        label: "OK".into(),
        bounds: [0.0, 0.0, 40.0, 20.0],
        enabled,
        focused: false,
        checked: None,
    };
    let mut widgets = Vec::new();
    push_or_refresh_widget(&mut widgets, ok(true));
    push_or_refresh_widget(&mut widgets, ok(false));
    assert_eq!(widgets, vec![ok(false)]);
    let moved = GuiAccessibleWidget {
        bounds: [50.0, 0.0, 90.0, 20.0],
        ..ok(true)
    };
    push_or_refresh_widget(&mut widgets, moved.clone());
    assert_eq!(widgets, vec![ok(false), moved]);
}

#[test]
fn record_drawn_text_publishes_a_static_text_label_with_its_rectangle() {
    let guard = begin_frame_capture();
    record_drawn_text("<TEXT>", [10.0, 20.0], [36.0, 14.0]);
    record_drawn_text("", [0.0, 0.0], [5.0, 5.0]);
    let widgets = finish_frame_capture(guard, [1.0, 1.0]);
    assert_eq!(
        widgets,
        vec![GuiAccessibleWidget {
            role: GuiAccessibleRole::StaticText,
            label: "<TEXT>".into(),
            bounds: [10.0, 20.0, 46.0, 34.0],
            enabled: true,
            focused: false,
            checked: None,
        }]
    );
}

#[test]
fn record_drawn_text_preserves_double_hash_in_sheet_text() {
    let guard = begin_frame_capture();
    record_drawn_text("REV ##A", [10.0, 20.0], [42.0, 14.0]);
    record_drawn_text("##LEADING", [10.0, 40.0], [50.0, 14.0]);
    record_widget(
        GuiAccessibleRole::Button,
        "Apply##hidden-id",
        [0.0, 0.0, 40.0, 20.0],
        true,
        false,
    );
    let widgets = finish_frame_capture(guard, [1.0, 1.0]);
    let labels: Vec<&str> = widgets.iter().map(|w| w.label.as_str()).collect();
    assert_eq!(labels, vec!["REV ##A", "##LEADING", "Apply"]);
}

fn run_in_imgui_frame(f: impl FnOnce(&imgui::Ui, &imgui::DrawListMut<'_>)) -> Vec<String> {
    let _lease = crate::test_context::acquire();
    let mut ctx = imgui::Context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [640.0, 480.0];
    ctx.fonts().build_rgba32_texture();
    let guard = begin_frame_capture();
    let ui = ctx.frame();
    let list = ui.get_background_draw_list();
    f(ui, &list);
    finish_frame_capture(guard, [1.0, 1.0])
        .into_iter()
        .map(|w| w.label)
        .collect()
}

#[test]
fn draw_recorded_text_skips_empty_and_records_non_empty_labels() {
    use crate::application::document_creation::workspaces::drawing_dimension::draw_primitives::draw_recorded_text;
    let labels = run_in_imgui_frame(|ui, list| {
        draw_recorded_text(ui, list, [10.0, 10.0], [1.0; 4], "");
        draw_recorded_text(ui, list, [20.0, 20.0], [1.0; 4], "76.6");
    });
    assert_eq!(labels, ["76.6"]);
}

#[test]
fn draw_formatted_text_records_primary_and_parenthesized_stacked_labels() {
    use crate::application::document_creation::workspaces::drawing_dimension::draw_primitives::draw_formatted_text;
    use oblikovati_model::drawing::{DrawingInspectionShape, FormattedDrawingDimension};
    let formatted = FormattedDrawingDimension {
        primary_text: "76.6 H7".into(),
        stacked_upper: Some("+0.030".into()),
        stacked_lower: Some("+0.000".into()),
        stacked_in_parens: true,
        stacked_divider: false,
        basic_frame: true,
        inspection_shape: DrawingInspectionShape::None,
    };
    let labels = run_in_imgui_frame(|ui, list| {
        draw_formatted_text(ui, list, [200.0, 150.0], &formatted, [1.0; 4]);
    });
    assert_eq!(labels, ["76.6 H7", "(", "+0.030", "+0.000", ")"]);
}
