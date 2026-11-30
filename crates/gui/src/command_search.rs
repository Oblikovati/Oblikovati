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
        label: "Constraint Visibility",
        category: "3D Sketch > Constrain > Constraint Visibility",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::OpenConstraintVisibilityDialog,
            )
        },
    },
    SearchableCommand {
        label: "Dimension",
        category: "3D Sketch > Constrain > Dimension",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartDimension),
    },
    SearchableCommand {
        label: "Driven Dimension",
        category: "3D Sketch > Format > Driven Dimension",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::ToggleDrivenDimension)
        },
    },
    SearchableCommand {
        label: "Dimension",
        category: "Route > Constrain > Dimension",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartDimension),
    },
    SearchableCommand {
        label: "Tangent",
        category: "3D Sketch > Constrain > Tangent",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartTangent),
    },
    SearchableCommand {
        label: "Tangent to Surface and Parallel to Plane",
        category: "3D Sketch > Work Features > Plane > Tangent to Surface and Parallel to Plane",
        keywords: "",
        action: || {
            GuiShellAction::WorkPlane(crate::GuiWorkPlaneAction::Start(
                crate::GuiWorkPlaneMode::TangentParallelToPlane,
            ))
        },
    },
    SearchableCommand {
        label: "Tangent to Surface and Parallel to Plane",
        category: "3D Model > Work Features > Plane > Tangent to Surface and Parallel to Plane",
        keywords: "",
        action: || {
            GuiShellAction::WorkPlane(crate::GuiWorkPlaneAction::Start(
                crate::GuiWorkPlaneMode::TangentParallelToPlane,
            ))
        },
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "3D Sketch > Constrain > Perpendicular",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::StartPerpendicularFromSearch,
            )
        },
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "Route > Constrain > Perpendicular",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::StartPerpendicularFromSearch,
            )
        },
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "Sketch > Constrain > Perpendicular",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Perpendicular),
    },
    SearchableCommand {
        label: "Parallel",
        category: "3D Sketch > Constrain > Parallel",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallel),
    },
    SearchableCommand {
        label: "Parallel to Line through Point",
        category: "3D Model > Work Features > Axis > Parallel to Line through Point",
        keywords: "",
        action: || {
            GuiShellAction::WorkAxis(crate::GuiWorkAxisAction::Start(
                crate::GuiWorkAxisMode::ParallelToLineThroughPoint,
            ))
        },
    },
    SearchableCommand {
        label: "Parallel to Line through Point",
        category: "3D Sketch > Work Features > Axis > Parallel to Line through Point",
        keywords: "",
        action: || {
            GuiShellAction::WorkAxis(crate::GuiWorkAxisAction::Start(
                crate::GuiWorkAxisMode::ParallelToLineThroughPoint,
            ))
        },
    },
    SearchableCommand {
        label: "Fix",
        category: "3D Sketch > Constrain > Fix",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartFix),
    },
    SearchableCommand {
        label: "Fix",
        category: "Sketch > Constrain > Fix",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Fix),
    },
    SearchableCommand {
        label: "Equal",
        category: "3D Sketch > Constrain > Equal",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartEqualFromSearch)
        },
    },
    SearchableCommand {
        label: "Equal",
        category: "Sketch > Constrain > Equal",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Equal),
    },
    SearchableCommand {
        label: "Mirror",
        category: "3D Model > Pattern > Mirror",
        keywords: "equal",
        action: || GuiShellAction::Mirror(crate::GuiMirrorAction::Open),
    },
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
        let mut label_enabled = Vec::new();
        let mut label_disabled = Vec::new();
        let mut kw_enabled = Vec::new();
        let mut kw_disabled = Vec::new();
        for entry in COMMANDS {
            let label_hit = needle.is_empty() || entry.label.to_ascii_lowercase().contains(&needle);
            let kw_hit = !label_hit && entry.keywords.to_ascii_lowercase().contains(&needle);
            if !label_hit && !kw_hit {
                continue;
            }
            let action = (entry.action)();
            match (label_hit, action.enabled(state)) {
                (true, true) => label_enabled.push((entry, action)),
                (true, false) if !needle.is_empty() => label_disabled.push(entry),
                (false, true) => kw_enabled.push((entry, action)),
                (false, false) if !needle.is_empty() => kw_disabled.push(entry),
                _ => {}
            }
        }
        let count =
            label_enabled.len() + label_disabled.len() + kw_enabled.len() + kw_disabled.len();
        let mut row_idx = 0usize;
        if draw_enabled_matches(ui, label_enabled, &mut row_idx, &mut first_action, actions) {
            return;
        }
        draw_disabled_matches(ui, label_disabled, &mut row_idx);
        if draw_enabled_matches(ui, kw_enabled, &mut row_idx, &mut first_action, actions) {
            return;
        }
        draw_disabled_matches(ui, kw_disabled, &mut row_idx);
        if count == 0 {
            ui.text_disabled("No matching commands");
        } else if entered && let Some(action) = first_action {
            actions.push(action);
            ui.close_current_popup();
        }
    }
}

fn draw_enabled_matches(
    ui: &Ui,
    list: Vec<(&SearchableCommand, GuiShellAction)>,
    row_idx: &mut usize,
    first_action: &mut Option<GuiShellAction>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    for (entry, action) in list {
        if first_action.is_none() {
            *first_action = Some(action.clone());
        }
        let row = format!(
            "{}  ({})##cmd-search-e-{}",
            entry.label, entry.category, *row_idx
        );
        *row_idx += 1;
        if ui.selectable(&row) {
            actions.push(action);
            ui.close_current_popup();
            return true;
        }
    }
    false
}

fn draw_disabled_matches(ui: &Ui, list: Vec<&SearchableCommand>, row_idx: &mut usize) {
    for entry in list {
        let _disabled = ui.begin_disabled(true);
        let row = format!(
            "{}  ({})##cmd-search-d-{}",
            entry.label, entry.category, *row_idx
        );
        *row_idx += 1;
        let _ = ui.selectable(&row);
    }
}
