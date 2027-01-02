// SPDX-License-Identifier: GPL-2.0-only
//! Focused unit tests for declarative `oblikovati-command-core` GUI modules.

mod accept_button_tests;
mod action_rules;
mod alias_notice_tests;
mod appearance_menu_tests;
mod appearance_windows_tests;
mod assembly_panels_tests;
mod assembly_simplify_tests;
mod asset_panel_tests;
mod base_feature_tests;
mod bom_window_tests;
mod browser_cameras_tests;
mod browser_groups_tests;
mod browser_layers_tests;
mod browser_locators_tests;
mod browser_representations_tests;
mod browser_rows_tests;
mod chrome_tests;
mod close_loop_notice_tests;
mod command_help_tests;
mod component_copies_tests;
mod component_menu_tests;
mod component_pattern_tests;
mod conflict_analysis_tests;
mod constraint_settings_tests;
mod coverage_render_tests;
mod drawing_panels_tests;
mod drawing_table_rows_tests;
mod image_viewer_window_tests;
mod motion_window_tests;
mod overlay_colors_tests;
mod panel_input_tests;
mod panel_menu_tests;
mod panel_preset_tests;
mod panel_quantity_tests;
mod panel_section_tests;
mod panel_table_tests;
mod panel_tests;
mod part_panels_tests;
mod precise_input_window_tests;
mod preset_store_tests;
mod prompt_prefs_tests;
mod question_frequency_tests;
mod recent_menu_tests;
mod relationship_window_tests;
mod share_sketch_tests;
mod shell_panels_tests;
mod shell_tests;
mod sketch3d_panels_tests;
mod sketch_item_toolbar_tests;
mod sketch_options_tests;
mod snap_spacing_tests;
mod source_breadcrumb_tests;
mod style_editor_tests;
mod table_editor_tests;
mod window_place_tests;

use super::*;
use oblikovati_api::types::PART_RIBBON;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandCatalog, CommandDescriptor,
    CustomViewId, InteractiveTool, KeyboardRouter, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, SelectorKind, ShortcutChord, ToolPick, ToolStepOutcome, TriggerMode,
};
use oblikovati_foundation::Dimension;

pub(super) fn full_test_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    spec.sections.push(PanelSection {
        id: "geometry".into(),
        title: "Input Geometry".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::Selector {
                id: "profiles".into(),
                label: "Profiles".into(),
                kind: SelectorKind::Profile,
                min_count: 1,
                max_count: Some(4),
                selected_count: 1,
            },
            PanelControlSpec::QuantityInput {
                id: "distance".into(),
                label: "Distance".into(),
                dimension: Dimension::Length,
                expression: "25 mm".into(),
                parameter_menu: true,
            },
            PanelControlSpec::EnumChoice {
                id: "operation".into(),
                label: "Operation".into(),
                options: vec!["Join".into(), "Cut".into(), "Intersect".into()],
                selected: "Join".into(),
                radio: true,
            },
            PanelControlSpec::EnumChoice {
                id: "direction".into(),
                label: "Direction".into(),
                options: vec!["Positive".into(), "Symmetric".into()],
                selected: "Positive".into(),
                radio: false,
            },
            PanelControlSpec::Toggle {
                id: "flip".into(),
                label: "Flip".into(),
                checked: false,
            },
            PanelControlSpec::TextInput {
                id: "label".into(),
                label: "Feature Name".into(),
                value: "Extrusion1".into(),
                required: true,
            },
            PanelControlSpec::CustomView {
                id: "rich_text".into(),
                label: "Rich Text".into(),
                view_id: CustomViewId("sketch.rich_text".into()),
            },
        ],
    });
    spec
}

pub(super) struct StubTool;

impl InteractiveTool for StubTool {
    fn command_id(&self) -> &str {
        "Create.Extrude"
    }
    fn prompt(&self) -> &str {
        "Select profile or enter distance:"
    }
    fn options(&self) -> &[&str] {
        &["Join", "Cut"]
    }
    fn panel_spec(&self) -> PropertyPanelSpec {
        full_test_panel_spec()
    }
    fn on_viewport_pick(&mut self, _: ToolPick) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: None,
        }
    }
    fn on_panel_edit(&mut self, _: &str, _: PanelValue) -> ToolStepOutcome {
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: None,
        }
    }
    fn on_command_token(&mut self, _: &oblikovati_command_core::CommandToken) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: "Created".into(),
        }
    }
    fn on_enter(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: "Committed".into(),
        }
    }
    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Cancelled".into(),
        }
    }
}

pub(super) fn sample_catalog_and_router() -> (CommandCatalog, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    for (id, name, tab, category, alias, enabled) in [
        ("Create.Extrude", "Extrude", "3D Model", "Create", "E", true),
        ("Modify.Fillet", "Fillet", "3D Model", "Modify", "F", true),
        (
            "Modify.Chamfer",
            "Chamfer",
            "3D Model",
            "Modify",
            "CH",
            true,
        ),
        (
            "Custom.Widget",
            "Custom Widget",
            "Tools",
            "Add-Ins",
            "CW",
            true,
        ),
        (
            "Edit.DisabledOp",
            "Disabled Op",
            "3D Model",
            "Modify",
            "DO",
            false,
        ),
    ] {
        let mut desc = CommandDescriptor::builtin(id, name);
        desc.ribbon = PART_RIBBON;
        desc.tab = tab.into();
        desc.category = category.into();
        desc.alias = alias.into();
        desc.enabled = enabled;
        desc.availability = CommandAvailability::Always;
        catalog.register(desc).unwrap();
    }
    let mut router = KeyboardRouter::with_canonical_defaults();
    router
        .register_operation(BindableOperation {
            operation_id: "Create.Extrude".into(),
            command_id: "Create.Extrude".into(),
            display_name: "Extrude".into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Ctrl+E").unwrap()),
        })
        .unwrap();
    (catalog, router)
}
