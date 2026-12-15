// SPDX-License-Identifier: GPL-2.0-only
//! Legacy fallback UI accessibility collectors used only when no rendered `GuiFrameOutput`
//! widget list is available yet (#4301).

use super::accessibility_ui::UiNodeCollector;
use crate::accessibility::frame::UiAccessibleNode;
use accesskit::Role;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{BrowserFeatureRow, GuiCommandState, GuiFrameEngine, GuiModelBrowser};

const TAB_TOP: f64 = 32.0;
const TAB_HEIGHT: f64 = 24.0;
const TAB_WIDTH: f64 = 140.0;
const BROWSER_LEFT: f64 = 8.0;
const BROWSER_RIGHT: f64 = 240.0;
const BROWSER_TOP: f64 = 96.0;
const ROW_HEIGHT: f64 = 22.0;

/// Extract visible UI controls from a legacy `GuiCommandState` snapshot.
pub(crate) fn collect_command_state_ui_nodes(
    commands: &GuiCommandState,
    window_width: f64,
) -> Vec<UiAccessibleNode> {
    let mut out = UiNodeCollector::new();
    push_document_tabs(&mut out, commands, window_width.max(1.0));
    let mut row_y = BROWSER_TOP;
    if let Some(browser) = &commands.browser {
        push_browser_nodes(&mut out, browser, &mut row_y);
    }
    push_drawing_nodes(&mut out, commands, &mut row_y);
    push_dimension_labels(&mut out, commands);
    out.finish()
}

/// Extract fallback UI controls for `DesktopRuntime` before its first `step_frame` render.
pub(crate) fn collect_runtime_fallback_nodes(
    shell: &GuiFrameEngine,
    browser_rows: &[BrowserFeatureRow],
    status_message: &str,
    extent: [u32; 2],
) -> Vec<UiAccessibleNode> {
    let mut out = UiNodeCollector::new();
    let width = f64::from(extent[0].max(1));
    let height = f64::from(extent[1].max(64));
    if let Some(spec) = shell.property_panel().active_spec() {
        push_property_panel_nodes(&mut out, spec, width);
    }
    if shell.command_window().is_open() {
        out.push(
            "Command Window",
            Role::TextInput,
            [8.0, height - 64.0, width - 8.0, height - 28.0],
        );
    }
    push_runtime_browser_rows(&mut out, browser_rows);
    out.push(
        status_message,
        Role::Status,
        [8.0, height - 24.0, width - 8.0, height],
    );
    out.finish()
}

fn push_document_tabs(out: &mut UiNodeCollector, commands: &GuiCommandState, window_width: f64) {
    let mut x = 8.0;
    for doc in commands.documents.iter().filter(|doc| doc.visible) {
        let right = (x + TAB_WIDTH).min(window_width);
        out.push(
            &doc.name,
            Role::Tab,
            [x, TAB_TOP, right, TAB_TOP + TAB_HEIGHT],
        );
        x = right + 4.0;
    }
}

fn push_browser_nodes(out: &mut UiNodeCollector, browser: &GuiModelBrowser, row_y: &mut f64) {
    push_browser_row(out, &browser.name, row_y);
    let names = browser
        .sketches
        .iter()
        .map(|s| s.name.as_str())
        .chain(browser.features.iter().map(|f| f.name.as_str()))
        .chain(browser.bodies.iter().map(|b| b.name.as_str()))
        .chain(browser.occurrences.iter().map(|o| o.name.as_str()))
        .chain(browser.layers.iter().map(|l| l.name.as_str()));
    for name in names {
        push_browser_row(out, name, row_y);
    }
}

fn push_drawing_nodes(out: &mut UiNodeCollector, commands: &GuiCommandState, row_y: &mut f64) {
    for doc in commands.drawing_documents.values() {
        push_drawing_document(out, doc, row_y);
    }
}

fn push_drawing_document(
    out: &mut UiNodeCollector,
    doc: &oblikovati_model::drawing::DrawingDocument,
    row_y: &mut f64,
) {
    for sheet in doc.sheets() {
        push_browser_row(out, &sheet.name, row_y);
        for view in &sheet.views {
            push_browser_row(out, &view.name, row_y);
        }
    }
}

fn push_dimension_labels(out: &mut UiNodeCollector, commands: &GuiCommandState) {
    for label in &commands.dimension_labels {
        let x = f64::from(label.pixel[0]);
        let y = f64::from(label.pixel[1]);
        out.push(
            &label.text,
            Role::Label,
            [x - 24.0, y - 10.0, x + 24.0, y + 10.0],
        );
    }
}

fn push_property_panel_nodes(
    out: &mut UiNodeCollector,
    spec: &PropertyPanelSpec,
    window_width: f64,
) {
    let right = 320.0_f64.min(window_width);
    out.push(&spec.title, Role::Dialog, [8.0, 64.0, right, 420.0]);
    let mut y = 96.0;
    for control in spec.sections.iter().flat_map(|s| &s.controls) {
        let (label, role) = panel_control_summary(control);
        out.push(label, role, [16.0, y, right - 16.0, y + ROW_HEIGHT]);
        y += ROW_HEIGHT + 4.0;
    }
    out.push("OK", Role::Button, [16.0, y, 96.0, y + 26.0]);
    out.push("Cancel", Role::Button, [104.0, y, 184.0, y + 26.0]);
}

fn panel_control_summary(control: &PanelControlSpec) -> (&str, Role) {
    match control {
        PanelControlSpec::Selector { label, .. } => (label, Role::Button),
        PanelControlSpec::QuantityInput { label, .. }
        | PanelControlSpec::TextInput { label, .. } => (label, Role::TextInput),
        PanelControlSpec::EnumChoice { label, .. } => (label, Role::ComboBox),
        PanelControlSpec::Toggle { label, .. } => (label, Role::CheckBox),
        PanelControlSpec::CustomView { label, .. } => (label, Role::GenericContainer),
    }
}

fn push_runtime_browser_rows(out: &mut UiNodeCollector, rows: &[BrowserFeatureRow]) {
    let mut y = BROWSER_TOP;
    for row in rows {
        push_browser_row(out, &row.name, &mut y);
    }
}

fn push_browser_row(out: &mut UiNodeCollector, name: &str, row_y: &mut f64) {
    let y0 = *row_y;
    let y1 = y0 + ROW_HEIGHT;
    out.push(name, Role::TreeItem, [BROWSER_LEFT, y0, BROWSER_RIGHT, y1]);
    *row_y = y1 + 2.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_command_core::{CustomViewId, PanelSection, SelectorKind};
    use oblikovati_foundation::{Dimension, FeatureId};
    use oblikovati_gui::{GuiDimensionLabel, GuiDimensionLabelRole};

    #[test]
    fn command_state_collects_tabs_browser_drawing_and_dimension_labels() {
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
        commands.documents.push(oblikovati_api::wire::DocumentInfo {
            id: 2,
            name: "Hidden.opd".into(),
            type_: "Part".into(),
            sub_type: String::new(),
            active: false,
            visible: false,
            dirty: false,
            express: false,
        });
        commands.browser = Some(GuiModelBrowser {
            name: "Part1".into(),
            ..Default::default()
        });
        commands
            .drawing_documents
            .insert(1, oblikovati_model::drawing::DrawingDocument::default());
        commands.dimension_labels.push(GuiDimensionLabel {
            pixel: [200, 150],
            line: None,
            witnesses: None,
            unit: Some("mm".into()),
            text: "25.00 mm".into(),
            basic_box: false,
            role: GuiDimensionLabelRole::Driving,
            edit: None,
        });
        let nodes = collect_command_state_ui_nodes(&commands, 1280.0);
        let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
        assert!(names.contains(&"Part1.opd"));
        assert!(!names.contains(&"Hidden.opd"));
        assert!(names.contains(&"Part1"));
        assert!(names.contains(&"25.00 mm"));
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
            kind: "Extrude".into(),
            editable: true,
            suppressed: false,
            healthy: true,
            health_summary: String::new(),
        }];
        let nodes = collect_runtime_fallback_nodes(&shell, &rows, "Ready", [1280, 800]);
        let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
        assert!(names.contains(&"Extrude"));
        assert!(names.contains(&"Profiles"));
        assert!(names.contains(&"Distance"));
        assert!(names.contains(&"Direction"));
        assert!(names.contains(&"Symmetric"));
        assert!(names.contains(&"Notes"));
        assert!(names.contains(&"OK"));
        assert!(names.contains(&"Cancel"));
        assert!(names.contains(&"Command Window"));
        assert!(names.contains(&"Extrusion1"));
        assert!(names.contains(&"Ready"));
    }
}
