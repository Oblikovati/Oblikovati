// SPDX-License-Identifier: GPL-2.0-only
//! Extract visible UI controls and rendered text runs into AccessKit `UiAccessibleNode`s (#4301).

use crate::accessibility::frame::UiAccessibleNode;
use accesskit::Role;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{BrowserFeatureRow, GuiCommandState, GuiFrameEngine, GuiModelBrowser};
use std::collections::BTreeSet;

/// Upper bound on published UI accessibility nodes so AT-SPI updates remain responsive.
pub(crate) const MAX_UI_ACCESSIBLE_NODES: usize = 512;

const TAB_TOP: f64 = 32.0;
const TAB_HEIGHT: f64 = 24.0;
const TAB_WIDTH: f64 = 140.0;
const BROWSER_LEFT: f64 = 8.0;
const BROWSER_RIGHT: f64 = 240.0;
const BROWSER_TOP: f64 = 96.0;
const ROW_HEIGHT: f64 = 22.0;

struct UiNodeCollector {
    nodes: Vec<UiAccessibleNode>,
    seen: BTreeSet<(String, [i32; 4])>,
}

impl UiNodeCollector {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            seen: BTreeSet::new(),
        }
    }

    fn push(&mut self, name: &str, role: Role, bounds: [f64; 4]) {
        let trimmed = name.trim();
        if trimmed.is_empty() || self.nodes.len() >= MAX_UI_ACCESSIBLE_NODES {
            return;
        }
        if bounds[2] <= bounds[0] || bounds[3] <= bounds[1] {
            return;
        }
        let key = (trimmed.to_owned(), quantize_bounds(bounds));
        if !self.seen.insert(key) {
            return;
        }
        self.nodes.push(UiAccessibleNode {
            name: trimmed.to_owned(),
            role,
            bounds,
        });
    }

    fn finish(self) -> Vec<UiAccessibleNode> {
        self.nodes
    }
}

/// Extract visible UI controls from `NativeHeadWindow`'s `GuiCommandState` snapshot.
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

/// Extract visible declarative UI controls from `DesktopRuntime` (`GuiFrameEngine` + rows + status).
pub(crate) fn collect_runtime_ui_nodes(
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
    for doc in &commands.documents {
        if !doc.visible {
            continue;
        }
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
    for sketch in &browser.sketches {
        push_browser_row(out, &sketch.name, row_y);
    }
    for feature in &browser.features {
        push_browser_row(out, &feature.name, row_y);
    }
    for body in &browser.bodies {
        push_browser_row(out, &body.name, row_y);
    }
    for occ in &browser.occurrences {
        push_browser_row(out, &occ.name, row_y);
    }
    for layer in &browser.layers {
        push_browser_row(out, &layer.name, row_y);
    }
}

fn push_drawing_nodes(out: &mut UiNodeCollector, commands: &GuiCommandState, row_y: &mut f64) {
    for doc in commands.drawing_documents.values() {
        for sheet in doc.sheets() {
            push_browser_row(out, &sheet.name, row_y);
            for view in &sheet.views {
                push_browser_row(out, &view.name, row_y);
            }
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
    for section in &spec.sections {
        for control in &section.controls {
            let (label, role) = panel_control_summary(control);
            out.push(label, role, [16.0, y, right - 16.0, y + ROW_HEIGHT]);
            y += ROW_HEIGHT + 4.0;
        }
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

fn quantize_bounds(bounds: [f64; 4]) -> [i32; 4] {
    bounds.map(|v| v.round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_command_core::{CustomViewId, PanelSection, SelectorKind};
    use oblikovati_foundation::{Dimension, FeatureId};
    use oblikovati_gui::{GuiDimensionLabel, GuiDimensionLabelRole};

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
    fn runtime_nodes_include_property_panel_browser_command_window_and_status() {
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
        let nodes = collect_runtime_ui_nodes(&shell, &rows, "Ready", [1280, 800]);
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
