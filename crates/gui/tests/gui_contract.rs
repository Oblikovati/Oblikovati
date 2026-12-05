// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-gui` (T10 #4273).

use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    CommandCatalog, CommandLine, CustomViewId, KeyRouteDecision, PanelMode, PropertyControlSpec,
    PropertyPanelSpec,
};
use oblikovati_foundation::{Diagnostic, DiagnosticSeverity, DocumentId};
use oblikovati_gui::{
    BrowserFeatureRow, DockLayoutState, DockableWindow, DockableWindowId, GLOBAL_SEARCH_WIDGET_ID,
    GuiFrameEngine, GuiIntent, PropertyPanelRenderer,
};
use oblikovati_part::{
    BooleanOp, ExtrudeRecipe, PartDocument, PartFeatureKind, PartFeaturePayload, edit_feature_tool,
    part_feature_slice, register_part_commands,
};
use oblikovati_sketch::register_sketch_slices;
use std::collections::BTreeSet;

/// T10 Acceptance Criterion: ONE parameterized test enumerating EVERY registered
/// `DockableWindow` and asserting active-tab restoration on close (D4).
#[test]
fn every_registered_dockable_window_restores_active_tab_on_close() {
    for &window_id in DockableWindowId::ALL {
        let mut layout = DockLayoutState::default();
        // Establish a known base tab, then open & focus the candidate window on top.
        let base = if window_id == DockableWindowId::ModelBrowser {
            DockableWindowId::CommandWindow
        } else {
            DockableWindowId::ModelBrowser
        };
        layout.open_and_focus(base);
        layout.open_and_focus(window_id);
        assert_eq!(layout.active_tab(), Some(window_id));
        assert!(layout.is_open(window_id));
        assert!(!window_id.title().is_empty());

        let before_restores = layout.viewport_focus_restored_count();
        let rendered = DockableWindow::dockable_window(window_id, &mut layout, true, |t| t.len());
        assert!(rendered.is_none());
        assert!(!layout.is_open(window_id));
        assert_eq!(
            layout.active_tab(),
            Some(base),
            "closing {window_id:?} must restore active tab {base:?}"
        );
        assert_eq!(layout.viewport_focus_restored_count(), before_restores + 1);
    }
}

#[test]
fn global_search_bar_command_window_dynamic_qat_and_customize_are_driven_from_command_catalog() {
    let mut catalog = CommandCatalog::new();
    let mut cmdline = CommandLine::new(64);
    register_part_commands(&mut catalog).unwrap();
    register_sketch_slices(&mut catalog).unwrap();

    let mut gui = GuiFrameEngine::default();
    assert_eq!(gui.search.widget_id, GLOBAL_SEARCH_WIDGET_ID);

    // Global Search Bar live query + click/Enter execution.
    gui.search.set_query("Loft", &catalog);
    assert!(gui.search.open);
    assert!(
        gui.search
            .results
            .iter()
            .any(|r| r.command_id == "Create.Loft")
    );
    let exec = gui.search.execute_selected().unwrap();
    assert_eq!(exec, "Create.Loft");
    assert!(!gui.search.open);

    gui.search.set_query("Fillet", &catalog);
    assert!(gui.search.execute_index(0).is_some());

    // Dynamic QAT supports 10+ arbitrary commands with automatic KeyTips (zero 3-item cap!).
    for &kind in PartFeatureKind::ALL.iter().take(10) {
        let id =
            oblikovati_command_core::CommandSlice::command_descriptor(&part_feature_slice(kind)).id;
        gui.qat.add_command(&catalog, id).unwrap();
    }
    assert_eq!(gui.qat.entries(&catalog).len(), 10);
    assert_eq!(gui.qat.activate_keytip("1"), Some("Create.Extrude"));
    assert_eq!(gui.qat.activate_keytip("0A"), Some("Modify.DeleteBody"));
    gui.qat.remove_command("Modify.DeleteBody");
    assert_eq!(gui.qat.entries(&catalog).len(), 9);
    assert!(gui.qat.add_command(&catalog, "NonExistent.Cmd").is_err());

    // Customize dialog lists BindableOperations and rebinds chords cleanly.
    gui.customize.open = true;
    gui.customize.filter = "extrude".into();
    assert!(!gui.customize.list_operations(&catalog).is_empty());
    gui.customize
        .rebind_shortcut(&mut catalog, "create.extrude", "Alt+E")
        .unwrap();

    // Docked Command Window: BeginCommandTyping seeds typing, autocomplete works, submit + history + Escape.
    let intent = gui.handle_key_decision(
        KeyRouteDecision::BeginCommandTyping('E'),
        &cmdline,
        &catalog,
    );
    assert!(intent.is_none());
    assert!(gui.command_window.focused);
    assert_eq!(gui.command_window.input_buffer, "E");
    assert!(!gui.command_window.autocomplete_items.is_empty());

    let res = gui.command_window.submit(&mut cmdline, &catalog);
    assert!(res.error.is_empty());
    assert!(!gui.command_window.scrollback.is_empty());

    gui.command_window.history_up(&cmdline, &catalog);
    assert_eq!(gui.command_window.input_buffer, "E");
    gui.command_window.history_down(&cmdline, &catalog);
    assert!(gui.command_window.input_buffer.is_empty());

    gui.command_window.handle_escape(&mut cmdline, &catalog);
    assert!(!gui.command_window.focused);

    // Ribbon + Marking Menu built dynamically from CommandCatalog.
    let frame = gui.build_frame(&catalog, &cmdline, Environment(1), None, None);
    assert!(!frame.ribbon.tabs.is_empty());
    assert!(!frame.marking_menu.slices.is_empty());
}

#[test]
fn model_browser_double_click_and_right_click_edit_and_generic_property_panel_renderer_cover_all_features()
 {
    let mut part = PartDocument::new(DocumentId::try_new(1).unwrap(), "PanelTest");
    let fid = part
        .add_feature(
            Some("BaseExtrude".into()),
            PartFeaturePayload::Extrude(ExtrudeRecipe {
                sketch_id: None,
                profile_index: 0,
                distance_cm: 2.0,
                taper_deg: 0.0,
                symmetric: false,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();

    let mut gui = GuiFrameEngine::new();
    gui.browser.set_rows(vec![BrowserFeatureRow {
        id: fid,
        name: "BaseExtrude".into(),
        kind_label: "Extrude".into(),
        suppressed: false,
        healthy: true,
    }]);
    gui.browser.select(fid);

    // Both double-click and right-click Edit emit identical GuiIntent::EditFeature(fid).
    assert_eq!(
        gui.browser.on_double_click(fid),
        Some(GuiIntent::EditFeature(fid))
    );
    assert_eq!(
        gui.browser.on_context_edit(fid),
        Some(GuiIntent::EditFeature(fid))
    );
    assert_eq!(
        gui.browser.on_context_toggle_suppress(fid),
        Some(GuiIntent::ToggleSuppressFeature {
            id: fid,
            suppressed: true,
        })
    );
    assert_eq!(
        gui.browser.on_context_delete(fid),
        Some(GuiIntent::DeleteFeature(fid))
    );

    // Generic PropertyPanelRenderer handles Edit tool spec + all 6 control types + custom view!
    let edit_tool = edit_feature_tool(&part, fid).unwrap();
    let edit_spec = edit_tool.panel_spec();
    let rendered_edit = PropertyPanelRenderer::render(&edit_spec);
    assert_eq!(rendered_edit.mode, PanelMode::Edit(fid));
    assert!(!rendered_edit.show_apply_and_new);
    assert!(!rendered_edit.sections.is_empty());

    let mut full_spec =
        PropertyPanelSpec::new("Test.AllControls", "All Controls", PanelMode::Create)
            .with_section(
                "Controls",
                vec![
                    PropertyControlSpec::Selector {
                        id: "sel".into(),
                        label: "Faces".into(),
                        accepted_kinds: vec!["Face".into()],
                        min_count: 1,
                        max_count: None,
                        selected: vec![],
                    },
                    PropertyControlSpec::QuantityExpression {
                        id: "qty".into(),
                        label: "Dist".into(),
                        expression: "10 mm".into(),
                        unit: "mm".into(),
                        allow_parameter_menu: true,
                    },
                    PropertyControlSpec::EnumChoice {
                        id: "op".into(),
                        label: "Op".into(),
                        options: vec!["Join".into(), "Cut".into()],
                        selected: 0,
                    },
                    PropertyControlSpec::Toggle {
                        id: "sym".into(),
                        label: "Symmetric".into(),
                        value: true,
                    },
                    PropertyControlSpec::Preset {
                        id: "pre".into(),
                        label: "Preset".into(),
                        presets: vec!["Default".into()],
                        active: Some("Default".into()),
                    },
                    PropertyControlSpec::Text {
                        id: "txt".into(),
                        label: "Name".into(),
                        value: "F1".into(),
                    },
                ],
            )
            .with_custom_view(CustomViewId::SketchRichText);
    full_spec.diagnostics.push(Diagnostic::new(
        DiagnosticSeverity::Warning,
        "W1",
        "Test.AllControls",
        "Check value",
    ));

    let mut catalog = CommandCatalog::new();
    register_part_commands(&mut catalog).unwrap();
    let cmdline = CommandLine::new(16);
    let frame = gui.build_frame(&catalog, &cmdline, Environment(1), Some(&full_spec), None);
    let panel = frame.property_panel.unwrap();
    assert_eq!(panel.sections[0].controls.len(), 6);
    assert_eq!(panel.custom_view, Some(CustomViewId::SketchRichText));
    assert!(panel.show_apply_and_new);
    assert_eq!(panel.diagnostic_messages.len(), 1);
}
