// SPDX-License-Identifier: GPL-2.0-only
//! Global command search popup in the application bar (#3918).
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons, icons::IconGlyph};
use imgui::{Key, Ui};

const COMMAND_SEARCH_POPUP: &str = "##command-search";

struct SearchableCommand {
    label: &'static str,
    category: &'static str,
    keywords: &'static str,
    action: fn() -> GuiShellAction,
}

const COMMANDS: &[SearchableCommand] = &[
    SearchableCommand {
        label: "Colinear",
        category: "3D Sketch > Constrain > Colinear",
        keywords: "collinear",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartColinear),
    },
    SearchableCommand {
        label: "Colinear",
        category: "Route > Constrain > Colinear",
        keywords: "collinear",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartColinear),
    },
    SearchableCommand {
        label: "On Line or Edge",
        category: "3D Model > Work Features > Axis > On Line or Edge",
        keywords: "colinear collinear",
        action: || {
            GuiShellAction::WorkAxis(crate::GuiWorkAxisAction::Start(
                crate::GuiWorkAxisMode::OnLineOrEdge,
            ))
        },
    },
    SearchableCommand {
        label: "Coincident",
        category: "3D Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCoincident),
    },
    SearchableCommand {
        label: "Coincident",
        category: "Route > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCoincident),
    },
    SearchableCommand {
        label: "Coincident",
        category: "Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Coincident),
    },
    SearchableCommand {
        label: "Construction",
        category: "3D Sketch > Format > Construction",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::ToggleConstruction),
    },
    SearchableCommand {
        label: "Construction Surfaces",
        category: "View > Visibility > Object Visibility > Construction Surfaces",
        keywords: "",
        action: || {
            GuiShellAction::SetOverlayVisibility(
                crate::GuiOverlayCategory::ConstructionSurfaces,
                true,
            )
        },
    },
    SearchableCommand {
        label: "Construction",
        category: "Sketch > Format > Construction",
        keywords: "",
        action: || {
            GuiShellAction::ToggleSketchFormat(
                oblikovati_model::sketch::SketchCurveFormat::Construction,
            )
        },
    },
    SearchableCommand {
        label: "Extract iFeature",
        category: "Manage > Author",
        keywords: "",
        action: || GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open),
    },
    SearchableCommand {
        label: "Insert iFeature",
        category: "3D Model > Manage > Insert",
        keywords: "",
        action: || GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::Open),
    },
    SearchableCommand {
        label: "Boss_round",
        category: "3D Model > Manage > Insert > Catalog",
        keywords: "",
        action: || {
            GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::OpenCatalog(
                "Boss_round".to_owned(),
            ))
        },
    },
    SearchableCommand {
        label: "iMate",
        category: "Manage > Author",
        keywords: "",
        action: || GuiShellAction::IMate(crate::GuiIMateAction::Open),
    },
    SearchableCommand {
        label: "Extrude",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::OpenExtrude,
    },
    SearchableCommand {
        label: "Revolve",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::Revolve(crate::GuiRevolveAction::Open),
    },
    SearchableCommand {
        label: "Sweep",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::Sweep(crate::GuiSweepAction::Open),
    },
    SearchableCommand {
        label: "Loft",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::Loft(crate::GuiLoftAction::Open),
    },
    SearchableCommand {
        label: "Hole",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::Hole(crate::GuiHoleAction::Open),
    },
    SearchableCommand {
        label: "Fillet",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::OpenFillet,
    },
    SearchableCommand {
        label: "Chamfer",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::OpenChamfer,
    },
    SearchableCommand {
        label: "Shell",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::OpenShellFeature,
    },
    SearchableCommand {
        label: "Bend Part",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::BendPart(crate::GuiBendPartAction::Open),
    },
    SearchableCommand {
        label: "Copy Object",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::CopyObject(crate::GuiCopyObjectAction::Open),
    },
    SearchableCommand {
        label: "Derive",
        category: "Manage > Insert",
        keywords: "",
        action: || GuiShellAction::Derive(crate::GuiDeriveAction::Open),
    },
    SearchableCommand {
        label: "Save",
        category: "File",
        keywords: "",
        action: || GuiShellAction::Save,
    },
];

/// Application-bar command search button and filterable popup.
#[derive(Default)]
pub(crate) struct CommandSearch {
    query: String,
    focus_input: bool,
    open_requested: bool,
}

impl CommandSearch {
    /// Draw the Search Commands trigger and popup inside the application bar.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let shortcut = ui.io().key_ctrl
            && ui.io().key_shift
            && !ui.io().want_text_input
            && ui.is_key_pressed_no_repeat(Key::P);
        if shortcut {
            self.open_requested = true;
            self.focus_input = true;
            self.query.clear();
        }
        let button_width = icons.cell([24., 24.])[0];
        let right = ui.window_size()[0] - button_width - 4.;
        if right > ui.item_rect_max()[0] + 4. {
            ui.same_line_with_pos(right);
            if icons.compact_button(ui, "Search Commands", IconGlyph::Find) {
                self.open_requested = true;
                self.focus_input = true;
                self.query.clear();
            }
        }
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(COMMAND_SEARCH_POPUP);
        }
        let Some(_popup) = ui.begin_popup(COMMAND_SEARCH_POPUP) else {
            return;
        };
        ui.text("Search Commands");
        if std::mem::take(&mut self.focus_input) {
            ui.set_keyboard_focus_here();
        }
        ui.set_next_item_width(260.);
        let entered = ui
            .input_text("##command-search-input", &mut self.query)
            .hint("Type a command name...")
            .enter_returns_true(true)
            .build();
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            ui.close_current_popup();
            return;
        }
        ui.separator();
        let needle = self.query.trim().to_ascii_lowercase();
        let mut first_action = None;
        let mut enabled_matches = Vec::new();
        let mut disabled_matches = Vec::new();
        for entry in COMMANDS {
            if !needle.is_empty()
                && !entry.label.to_ascii_lowercase().contains(&needle)
                && !entry.keywords.to_ascii_lowercase().contains(&needle)
            {
                continue;
            }
            let action = (entry.action)();
            if action.enabled(state) {
                enabled_matches.push((entry, action));
            } else if !needle.is_empty() {
                disabled_matches.push(entry);
            }
        }
        let count = enabled_matches.len() + disabled_matches.len();
        for (idx, (entry, action)) in enabled_matches.into_iter().enumerate() {
            if first_action.is_none() {
                first_action = Some(action.clone());
            }
            let row = format!("{}  ({})##cmd-search-e-{idx}", entry.label, entry.category);
            if ui.selectable(&row) {
                actions.push(action);
                ui.close_current_popup();
                return;
            }
        }
        for (idx, entry) in disabled_matches.into_iter().enumerate() {
            let _disabled = ui.begin_disabled(true);
            let row = format!("{}  ({})##cmd-search-d-{idx}", entry.label, entry.category);
            let _ = ui.selectable(&row);
        }
        if count == 0 {
            ui.text_disabled("No matching commands");
        } else if entered && let Some(action) = first_action {
            actions.push(action);
            ui.close_current_popup();
        }
    }
}
