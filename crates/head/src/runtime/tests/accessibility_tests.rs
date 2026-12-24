// SPDX-License-Identifier: GPL-2.0-only
//! External unit tests for `runtime::accessibility_ui` and `runtime::accessibility_legacy`
//! (ADR-0045 external unit test submodule, #4301).

use crate::accessibility::frame::FrameSemantics;
use crate::runtime::{
    accessibility_legacy::collect_runtime_fallback_nodes,
    accessibility_ui::{MAX_UI_ACCESSIBLE_NODES, UiNodeCollector, collect_gui_widgets_ui_nodes},
};
use accesskit::{Role, Toggled};
use oblikovati_command_core::{
    CustomViewId, PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::{Dimension, FeatureId};
use oblikovati_gui::{BrowserFeatureRow, GuiAccessibleRole, GuiAccessibleWidget, GuiFrameEngine};

#[test]
fn collector_filters_empty_deduplicates_and_caps_at_max_nodes() {
    let mut out = UiNodeCollector::new();
    out.push("   ", Role::Label, [0.0, 0.0, 20.0, 12.0]);
    out.push("Degenerate", Role::Label, [10.0, 10.0, 10.0, 20.0]);
    out.push("Apply", Role::Button, [10.0, 20.0, 50.0, 34.0]);
    out.push("Apply", Role::Button, [10.0, 20.0, 50.0, 34.0]);
    for i in 0..(MAX_UI_ACCESSIBLE_NODES + 20) {
        let y = (i as f64) * 10.0;
        out.push(&format!("Item{i}"), Role::Label, [0.0, y, 50.0, y + 8.0]);
    }
    let nodes = out.finish();
    assert_eq!(nodes.len(), MAX_UI_ACCESSIBLE_NODES);
    assert_eq!(nodes[0].name, "Apply");
    assert_eq!(nodes[0].role, Role::Button);
}

#[test]
fn gui_widgets_map_real_bounds_and_roles_without_hardcoded_constants() {
    let widgets = vec![
        GuiAccessibleWidget {
            role: GuiAccessibleRole::Toolbar,
            label: "Ribbon".into(),
            bounds: [0.0, 0.0, 1280.0, 145.0],
            enabled: true,
            focused: false,
            checked: None,
            value: None,
        },
        GuiAccessibleWidget {
            role: GuiAccessibleRole::Dialog,
            label: "Extrude".into(),
            bounds: [42.0, 150.0, 352.0, 570.0],
            enabled: true,
            focused: true,
            checked: None,
            value: None,
        },
        GuiAccessibleWidget {
            role: GuiAccessibleRole::StatusBar,
            label: "Ready".into(),
            bounds: [0.0, 776.0, 1280.0, 800.0],
            enabled: true,
            focused: false,
            checked: None,
            value: None,
        },
    ];
    let nodes = collect_gui_widgets_ui_nodes(&widgets);
    assert_eq!(nodes.len(), 3);
    assert_eq!(nodes[0].role, Role::Toolbar);
    assert_eq!(nodes[0].bounds, [0.0, 0.0, 1280.0, 145.0]);
    assert_eq!(nodes[1].role, Role::Dialog);
    assert_eq!(nodes[1].bounds, [42.0, 150.0, 352.0, 570.0]);
    assert_eq!(nodes[2].role, Role::Status);
    assert_eq!(nodes[2].bounds, [0.0, 776.0, 1280.0, 800.0]);
}

#[test]
fn runtime_fallback_includes_property_panel_browser_command_window_and_status() {
    let _lease = crate::test_context::acquire();
    let mut shell = GuiFrameEngine::new().expect("gui engine");
    let mut spec = PropertyPanelSpec::new("Part.Extrude", "Extrude");
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: "Shape".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::Selector {
                id: "profile".into(),
                label: "Profiles".into(),
                kind: SelectorKind::Profile,
                min_count: 1,
                max_count: None,
                selected_count: 0,
            },
            PanelControlSpec::QuantityInput {
                id: "dist".into(),
                label: "Distance".into(),
                dimension: Dimension::Length,
                expression: "10 mm".into(),
                parameter_menu: true,
            },
            PanelControlSpec::EnumChoice {
                id: "dir".into(),
                label: "Direction".into(),
                options: vec!["Default".into()],
                selected: "Default".into(),
                radio: false,
            },
            PanelControlSpec::Toggle {
                id: "sym".into(),
                label: "Symmetric".into(),
                checked: false,
            },
            PanelControlSpec::CustomView {
                id: "custom".into(),
                label: "Notes".into(),
                view_id: CustomViewId("rich_text".into()),
            },
        ],
    });
    shell.open_property_panel(spec);
    shell.command_window_mut().set_open(true);
    let rows = vec![BrowserFeatureRow {
        id: FeatureId::new(1).unwrap(),
        name: "Extrusion1".into(),
        kind: "Extrude",
        editable: true,
        suppressed: false,
        healthy: true,
        health_summary: String::new(),
    }];
    let nodes = collect_runtime_fallback_nodes(&shell, &rows, "Ready", [1280, 800]);
    let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    for expected in [
        "Extrude",
        "Profiles",
        "Distance",
        "Direction",
        "Symmetric",
        "Notes",
        "OK",
        "Cancel",
        "Command Window",
        "Extrusion1",
        "Ready",
    ] {
        assert!(
            names.contains(&expected),
            "missing {expected:?} in {names:?}"
        );
    }
}

fn radio_widget(label: &str, x: f32, checked: bool) -> GuiAccessibleWidget {
    GuiAccessibleWidget {
        role: GuiAccessibleRole::RadioButton,
        label: label.into(),
        bounds: [x, 120.0, x + 60.0, 144.0],
        enabled: true,
        focused: false,
        checked: Some(checked),
        value: None,
    }
}

fn frame_tree_for_widgets(widgets: &[GuiAccessibleWidget]) -> accesskit::TreeUpdate {
    FrameSemantics {
        title: "Part1.opd".into(),
        maximized: false,
        enabled: true,
        bounds: [[0.0; 4]; 3],
        focused: None,
        prompt: None,
        ui_nodes: collect_gui_widgets_ui_nodes(widgets),
    }
    .tree()
}

fn find_tree_node<'a>(tree: &'a accesskit::TreeUpdate, label: &str) -> &'a accesskit::Node {
    &tree
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(label))
        .unwrap_or_else(|| panic!("missing AccessKit node {label:?}"))
        .1
}

#[test]
fn radio_button_checked_emits_accesskit_radio_role_and_toggled_state() {
    let tree = frame_tree_for_widgets(&[
        radio_widget("Join", 10.0, true),
        radio_widget("Cut", 80.0, false),
    ]);
    let join = find_tree_node(&tree, "Join");
    let cut = find_tree_node(&tree, "Cut");
    assert_eq!(join.role(), Role::RadioButton);
    assert_eq!(join.toggled(), Some(Toggled::True));
    assert_eq!(cut.role(), Role::RadioButton);
    assert_eq!(cut.toggled(), Some(Toggled::False));
}
