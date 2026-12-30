// SPDX-License-Identifier: GPL-2.0-only
//! Populated [`PropertyPanelSpec`] definitions for all declarative application shell panels.

use super::ShellPanelKind;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

/// Build a populated [`PropertyPanelSpec`] with real sections and controls for `kind`.
pub(super) fn build_shell_panel_spec(kind: ShellPanelKind) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(kind.command_id(), kind.title());
    spec.has_pages = matches!(
        kind,
        ShellPanelKind::DocumentSettings
            | ShellPanelKind::ConstraintSettings
            | ShellPanelKind::ApplicationOptions
    );
    spec.sections = sections_for_kind(kind);
    spec
}

fn sections_for_kind(kind: ShellPanelKind) -> Vec<PanelSection> {
    use ShellPanelKind as K;
    match kind {
        K::HomeNewDocument => home_new_document_sections(),
        K::Projects => projects_sections(),
        K::DocumentSettings => document_settings_default_sections(),
        K::ApplicationOptions => application_options_sections(),
        K::SketchOptions | K::ConstraintSettings => sketch_sections(kind),
        K::RibbonCustomization => ribbon_customization_sections(),
        K::KeyboardMarkingMenu => keyboard_marking_menu_sections(),
        K::ThemeColorScheme => theme_color_scheme_sections(),
        K::MaterialAppearanceBrowser => asset_panel_default_sections(),
        K::ModelStateTable => model_state_table_sections(),
        K::CommandSearch => command_search_sections(),
        K::AttachPointCloud => attach_point_cloud_sections(),
        K::ImportBodies => import_sections(),
        K::WindowLayoutDocking => window_layout_docking_sections(),
    }
}

fn document_settings_default_sections() -> Vec<PanelSection> {
    super::document_settings_panel::document_settings_pages(&Default::default())
}

fn sketch_sections(kind: ShellPanelKind) -> Vec<PanelSection> {
    if kind == ShellPanelKind::ConstraintSettings {
        let start = oblikovati_command_core::default_sketch_settings();
        return super::constraint_settings_panel::constraint_settings_pages(&(
            Default::default(),
            start,
        ));
    }
    super::sketch_options_panel::sketch_options_sections(&Default::default(), None)
}

fn asset_panel_default_sections() -> Vec<PanelSection> {
    super::asset_panel::asset_panel_sections(None, &Default::default(), "")
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).into()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn home_new_document_sections() -> Vec<PanelSection> {
    vec![section(
        "template",
        "New Document",
        vec![
            choice(
                "document_kind",
                "Template",
                &["Part", "Assembly", "Drawing"],
                "Part",
            ),
            text("document_name", "Name", "Part1", true),
        ],
    )]
}

fn projects_sections() -> Vec<PanelSection> {
    vec![section(
        "project",
        "Active Project",
        vec![
            text("project_name", "Project Name", "Default", true),
            text("workspace_path", "Workspace Path", ".", false),
        ],
    )]
}

fn application_options_sections() -> Vec<PanelSection> {
    let sketch = super::sketch_options_panel::sketch_options_page(&Default::default());
    vec![general_options_page(), sketch]
}

fn general_options_page() -> PanelSection {
    section(
        "general",
        "General & Display",
        vec![
            choice(
                "startup_action",
                "Startup Action",
                &["New Part", "Home"],
                "Home",
            ),
            choice("theme", "UI Theme", &["Dark", "Light"], "Dark"),
            toggle("save_dependents", "Save Dependents", false),
        ],
    )
}

fn ribbon_customization_sections() -> Vec<PanelSection> {
    vec![section(
        "ribbon",
        "Ribbon & Key Tips",
        vec![
            text("ribbon_tab", "Active Tab", "3D Model", true),
            toggle("show_key_tips", "Show Key Tips", false),
        ],
    )]
}

fn keyboard_marking_menu_sections() -> Vec<PanelSection> {
    vec![section(
        "shortcuts",
        "Keyboard & Marking Menu",
        vec![
            text("action_id", "Command ID", "Create.Extrude", true),
            text("shortcut", "Shortcut Chord", "Ctrl+E", false),
            toggle("marking_menu_enabled", "Enable Marking Menu", true),
        ],
    )]
}

fn theme_color_scheme_sections() -> Vec<PanelSection> {
    vec![section(
        "appearance",
        "Theme & Color Scheme",
        vec![
            choice("theme", "UI Theme", &["Dark", "Light"], "Dark"),
            choice(
                "color_scheme",
                "Viewport Scheme",
                &["Default", "Presentation", "High Contrast", "Sky"],
                "Default",
            ),
        ],
    )]
}

fn model_state_table_sections() -> Vec<PanelSection> {
    vec![section(
        "model_state",
        "Model State",
        vec![
            text("state_name", "State Name", "Primary", true),
            toggle("suppress_selected", "Suppress Selected", false),
        ],
    )]
}

fn attach_point_cloud_sections() -> Vec<PanelSection> {
    vec![section(
        "scan",
        "Scan",
        vec![
            text("scan_file", "File", "", true),
            text("scan_name", "Name (empty: automatic)", "", false),
        ],
    )]
}

fn import_sections() -> Vec<PanelSection> {
    let file = text("import_file", "File", "", true);
    vec![section("import", "File", vec![file])]
}

fn command_search_sections() -> Vec<PanelSection> {
    vec![section(
        "search",
        "Command Search",
        vec![
            text("query", "Query", "", false),
            toggle("include_aliases", "Include Aliases", true),
        ],
    )]
}

fn window_layout_docking_sections() -> Vec<PanelSection> {
    let edges: Vec<&str> = super::ShellDockEdge::ALL
        .iter()
        .map(|e| e.label())
        .collect();
    let default_edge = super::ShellDockEdge::Left.label();
    let scales = &["1.0", "1.25", "1.5", "2.0"];
    vec![section(
        "layout",
        "Window Layout & Docking",
        vec![
            choice("dock_edge", "Panel Dock Edge", &edges, default_edge),
            choice("ui_scale", "UI Scale", scales, "1.0"),
            toggle("show_browser", "Show Model Browser", true),
        ],
    )]
}
