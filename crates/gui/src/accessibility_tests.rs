// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::declarative::accessible_capture::push_or_refresh_widget;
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
        widgets.iter().any(|w| w.role == GuiAccessibleRole::Tab
            && w.label == "Part1.opd"
            && w.checked == Some(true)),
        "expected Part1.opd as the active tab"
    );
    assert!(
        widgets
            .iter()
            .any(|w| w.role == GuiAccessibleRole::Button && w.label == "Close Part1.opd"),
        "expected a named close button on the Part1.opd tab"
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
    commands.drawing_documents.insert(
        1,
        crate::declarative::view_models::drawing::GuiDrawingDocument::new(),
    );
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
        value: None,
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
fn a_row_of_the_viewport_menu_is_one_menu_item_and_no_button() {
    let mut request = drawing_frame_request(Vec::new());
    request.commands.viewport_menu = Some(crate::GuiViewportMenu {
        token: 1,
        sectors: Vec::new(),
        rows: vec![crate::GuiViewportMenuRow::new(
            "Suppress All",
            crate::GuiShellAction::RunCommand("Test.Row".into()),
        )],
    });
    let mut engine = GuiFrameEngine::new().expect("engine");
    engine.frame(&request).expect("the menu opens");
    let shown = engine.frame(&request).expect("the menu is open");
    let widgets = shown.accessible_widgets.iter();
    let roles: Vec<_> = widgets
        .filter(|widget| widget.label == "Suppress All")
        .map(|widget| widget.role)
        .collect();
    assert_eq!(roles, [GuiAccessibleRole::ListItem]);
}

/// A test context must not write its window places into the source tree (#4432).
#[test]
fn a_test_context_has_no_settings_file() {
    assert_eq!(crate::test_context::create().ini_filename(), None);
}

/// A screen reader must hear "tree item" for a row of the browser, not "list item" (#4434).
#[test]
fn a_row_of_the_browser_is_a_tree_item() {
    let row = |role| GuiAccessibleWidget {
        role,
        label: "Default Border".into(),
        bounds: [0.0, 0.0, 90.0, 20.0],
        enabled: true,
        focused: false,
        checked: None,
        value: None,
    };
    let mut widgets = Vec::new();
    push_or_refresh_widget(&mut widgets, row(GuiAccessibleRole::ListItem));
    push_or_refresh_widget(&mut widgets, row(GuiAccessibleRole::TreeItem));
    assert_eq!(widgets, vec![row(GuiAccessibleRole::TreeItem)]);
    // The row of a component that is edited in its assembly is a text (#4433).
    let mut widgets = vec![row(GuiAccessibleRole::StaticText)];
    push_or_refresh_widget(&mut widgets, row(GuiAccessibleRole::TreeItem));
    assert_eq!(widgets, vec![row(GuiAccessibleRole::TreeItem)]);
}

/// The browser showed the results of a search as texts, and no test could find the rows (#4404).
#[test]
fn a_text_that_is_a_row_of_a_tree_is_one_tree_row() {
    let row = |role| GuiAccessibleWidget {
        role,
        label: "Extrusion1".into(),
        bounds: [0., 0., 80., 20.],
        enabled: true,
        focused: false,
        checked: None,
        value: None,
    };
    let mut widgets = Vec::new();
    push_or_refresh_widget(&mut widgets, row(GuiAccessibleRole::StaticText));
    push_or_refresh_widget(&mut widgets, row(GuiAccessibleRole::TreeItem));
    assert_eq!(widgets, vec![row(GuiAccessibleRole::TreeItem)]);
}

/// A list of 40 rows with a height for four of them.
fn long_list_widgets() -> Vec<GuiAccessibleWidget> {
    use crate::accessible_controls::AccessibleControls;
    let mut context = crate::test_context::create();
    context.io_mut().display_size = [400., 400.];
    context.fonts().build_rgba32_texture();
    let ui = context.new_frame();
    let guard = begin_frame_capture();
    ui.window("Rows")
        .size([300., 300.], imgui::Condition::Always)
        .build(|| {
            ui.child_window("##list").size([200., 80.]).build(|| {
                for row in 0..40 {
                    ui.choice_row(format!("Row {row}"));
                }
            });
            let _name = crate::declarative::accessible_values::name_hidden_caption("Large: Row 0");
            ui.check_row("##large-0", &mut true);
        });
    let widgets = finish_frame_capture(guard, [1.; 2]);
    context.render();
    widgets
}

#[test]
fn a_row_below_the_edge_of_its_list_has_a_name_but_no_place() {
    let widgets = long_list_widgets();
    let named = |name: &str| widgets.iter().find(|one| one.label == name).unwrap();
    assert!(!named("Row 0").is_scrolled_away());
    assert!(named("Row 39").is_scrolled_away(), "{:?}", named("Row 39"));
    // A place outside the list belongs to the check box below it.
    let below = named("Large: Row 0").bounds[1];
    assert!(
        widgets
            .iter()
            .filter(|one| one.label.starts_with("Row"))
            .all(|one| one.bounds[3] <= below)
    );
}

#[test]
fn a_control_without_a_caption_tells_the_name_that_its_owner_gives() {
    let widgets = long_list_widgets();
    let option = widgets
        .iter()
        .find(|one| one.label == "Large: Row 0")
        .unwrap();
    assert_eq!(
        (option.role, option.checked),
        (GuiAccessibleRole::CheckBox, Some(true))
    );
}

#[test]
fn a_ribbon_panel_tells_its_title() {
    let _lease = crate::test_context::acquire();
    let mut engine = GuiFrameEngine::new().expect("gui engine");
    let frame = engine
        .frame(&drawing_frame_request(Vec::new()))
        .expect("frame");
    let title = |one: &&GuiAccessibleWidget| one.label.ends_with(" panel");
    assert!(
        frame.accessible_widgets.iter().any(|one| title(&one)),
        "{:?}",
        frame.accessible_widgets
    );
}
