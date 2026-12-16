// SPDX-License-Identifier: GPL-2.0-only
//! Model browser tree rendering and context menu for assembly occurrences.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::assembly_dialogs::GuiInPlaceComponentKind as InPlaceComponentKind;
use crate::{
    GuiAssemblyInPlaceAction, GuiBrowserOccurrence, GuiCommandState, GuiModelBrowser,
    GuiShellAction,
};
use imgui::{MouseButton, StyleColor, Ui};

const VIRTUAL_ICON_COLOR: [f32; 4] = [0.58, 0.44, 0.96, 1.0];

pub(super) fn draw_occurrences(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    rows: &[GuiBrowserOccurrence],
    expansion: Option<bool>,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, row) in rows.iter().enumerate() {
        let _id = ui.push_id(format!("occurrence-{index}"));
        let _muted = (row.suppressed || row.hidden).then(|| {
            ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled))
        });
        if row.virtual_ {
            occurrence_leaf(ui, state, browser, row, view, actions);
        } else {
            occurrence_branch(ui, state, browser, row, expansion, view, actions);
        }
    }
}

fn occurrence_highlighted(browser: &GuiModelBrowser, row: &GuiBrowserOccurrence) -> bool {
    browser.selected_occurrence.as_ref() == Some(&row.path)
        || browser.focused_occurrence.as_ref() == Some(&row.path)
}

fn occurrence_leaf(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    row: &GuiBrowserOccurrence,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let selected = occurrence_highlighted(browser, row);
    ui.text_colored(VIRTUAL_ICON_COLOR, "[V]");
    ui.same_line_with_spacing(0., 4.);
    if ui.selectable_config(&row.name).selected(selected).build() {
        select_occurrence(state, row, actions);
    }
    crate::accessibility::record_tree_item(ui, &row.name, !row.suppressed);
    occurrence_menu(ui, state, row, view, actions);
    occurrence_badges(ui, row);
}

fn occurrence_branch(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    row: &GuiBrowserOccurrence,
    expansion: Option<bool>,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let selected = occurrence_highlighted(browser, row);
    let force_open = state
        .assembly_constraint
        .as_ref()
        .is_some_and(|ac| ac.expanded_occurrences.iter().any(|name| name == &row.name))
        || state
            .assembly_in_place
            .as_ref()
            .is_some_and(|ip| ip.expanded_occurrences.iter().any(|name| name == &row.name));
    let has_rels = !row.relationships.is_empty()
        || state.assembly_constraint.as_ref().is_some_and(|ac| {
            ac.relationships
                .iter()
                .any(|rel| rel.occurrences.iter().any(|o| o == &row.name))
        });
    let default_open = !row.children.is_empty() || has_rels || force_open;
    let node = ui
        .tree_node_config(&row.name)
        .open_on_arrow(true)
        .default_open(default_open)
        .selected(selected);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None if force_open => node.opened(true, imgui::Condition::Always).push(),
        None => node.push(),
    };
    crate::accessibility::record_tree_item(ui, &row.name, !row.suppressed);
    if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: row.path.clone(),
            },
        ));
    } else if ui.is_item_clicked() && !ui.is_item_toggled_open() {
        select_occurrence(state, row, actions);
    }
    occurrence_menu(ui, state, row, view, actions);
    occurrence_badges(ui, row);
    if let Some(_node) = token {
        if row.children.is_empty() {
            draw_occurrence_subtree(ui, state, row, expansion, actions);
        } else {
            if row.component_kind == InPlaceComponentKind::Assembly {
                draw_subassembly_folders(ui, state, row, expansion, actions);
            }
            draw_occurrences(ui, state, browser, &row.children, expansion, view, actions);
        }
        crate::browser_assembly_relationships::draw_occurrence_relationships(
            ui,
            state,
            &row.name,
            &row.relationships,
            actions,
        );
    }
}

fn draw_occurrence_subtree(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserOccurrence,
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    let reps = ui.tree_node_config("Representations").default_open(true);
    let reps_token = match expansion {
        Some(open) => reps.opened(open, imgui::Condition::Always).push(),
        None => reps.push(),
    };
    crate::accessibility::record_tree_item(ui, "Representations", true);
    if let Some(_reps) = reps_token {
        ui.text_disabled("Model State: [Primary]");
        crate::accessibility::record_tree_item(ui, "Model State: [Primary]", false);
    }
    match row.component_kind {
        InPlaceComponentKind::SheetMetal => {
            let folded = ui
                .tree_node_config("Folded Model")
                .default_open(true)
                .push();
            crate::accessibility::record_tree_item(ui, "Folded Model", true);
            if let Some(_folded) = folded {
                ui.text_disabled("Sheet Metal Defaults");
            }
        }
        InPlaceComponentKind::Assembly => {
            if let Some(_rels) = ui
                .tree_node_config("Relationships")
                .default_open(false)
                .push()
            {
                ui.text_disabled("(none)");
            }
        }
        InPlaceComponentKind::Part => {}
    }
    crate::browser_assembly_relationships::draw_occurrence_origin(
        ui, state, &row.name, expansion, actions,
    );
    crate::browser_assembly_relationships::draw_occurrence_ucs(ui, state, &row.name, actions);
}

fn draw_subassembly_folders(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserOccurrence,
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    let _ = ui
        .tree_node_config("Representations")
        .default_open(false)
        .push();
    let _ = ui
        .tree_node_config("Relationships")
        .default_open(false)
        .push();
    crate::browser_assembly_relationships::draw_occurrence_origin(
        ui, state, &row.name, expansion, actions,
    );
}

fn occurrence_badges(ui: &Ui, row: &GuiBrowserOccurrence) {
    if row.deferred {
        ui.same_line();
        ui.text_disabled("[Express]");
    }
    if let Some(error) = &row.error {
        ui.same_line();
        ui.text_colored([1., 0.35, 0.25, 1.], "[unresolved]");
        if ui.is_item_hovered() {
            ui.tooltip_text(error);
        }
    }
}

fn select_occurrence(
    state: &GuiCommandState,
    row: &GuiBrowserOccurrence,
    actions: &mut Vec<GuiShellAction>,
) {
    actions.push(GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice: crate::GuiBrowserChoice::Occurrence(row.path.clone()),
    });
}

fn occurrence_menu(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserOccurrence,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_popup_context_item() else {
        return;
    };
    let top_level_ready = row.path.len() == 1 && !state.transaction_open;
    if row.virtual_ {
        draw_virtual_occurrence_menu(ui, state, row, top_level_ready, view, actions);
        return;
    }
    let _ = crate::accessibility::menu_item_enabled(ui, "Open File Location", top_level_ready);
    let _ = crate::accessibility::menu_item_enabled(ui, "Copy File Path", top_level_ready);
    let _ = crate::accessibility::menu_item_enabled(ui, "Delete", top_level_ready);
    let _ = crate::accessibility::menu_item_enabled(ui, "Undo Isolate", false);
    let _ = crate::accessibility::menu_item_enabled(ui, "Show Relationships", false);
    ui.separator();
    let free_move = GuiShellAction::AssemblyPlacement(crate::GuiAssemblyPlacementAction::FreeMove(
        crate::GuiAssemblyFreeMoveAction::StartForOccurrence(row.path.clone()),
    ));
    if crate::accessibility::menu_item_enabled(
        ui,
        "Free Move",
        top_level_ready && free_move.enabled(state),
    ) {
        actions.push(free_move);
    }
    let _ = crate::accessibility::menu_item_enabled(ui, "Free Rotate", top_level_ready);
    let _ = crate::accessibility::menu_item_enabled(ui, "Representation", top_level_ready);
    let _ = crate::accessibility::menu_item_enabled(ui, "Substitute", false);
    draw_bom_structure_submenu(ui, row, top_level_ready, actions);
    ui.separator();
    if menu_item_sel_en(ui, "Visibility", !row.hidden, top_level_ready) {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SetOccurrenceVisible {
                path: row.path.clone(),
                visible: row.hidden,
            },
        });
    }
    if menu_item_sel_en(ui, "Grounded", row.grounded, top_level_ready) {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SetOccurrenceGrounded {
                path: row.path.clone(),
                grounded: !row.grounded,
            },
        });
    }
    if menu_item_sel_en(ui, "Enabled", !row.disabled, top_level_ready) {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SetOccurrenceEnabled {
                path: row.path.clone(),
                enabled: row.disabled,
            },
        });
    }
    if menu_item_sel_en(ui, "Suppress", row.suppressed, top_level_ready) {
        view.occurrence_suppression.request(
            state.document.unwrap_or(0),
            row.path.clone(),
            !row.suppressed,
        );
    }
    ui.separator();
    if crate::accessibility::menu_item_enabled(ui, "Properties", top_level_ready) {
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::OpenOccurrenceProperties {
                path: row.path.clone(),
            },
        ));
    }
    let _ = crate::accessibility::menu_item_enabled(ui, "Instance Properties", top_level_ready);
    if crate::accessibility::menu_item_enabled(
        ui,
        "iProperties",
        GuiShellAction::OpenIProperties.enabled(state),
    ) {
        actions.push(GuiShellAction::OpenIProperties);
    }
    let _ = crate::accessibility::menu_item_enabled(ui, "AEC Properties", top_level_ready);
}

fn menu_item_sel_en(ui: &Ui, label: &str, selected: bool, enabled: bool) -> bool {
    let clicked = ui
        .menu_item_config(label)
        .selected(selected)
        .enabled(enabled)
        .build();
    crate::accessibility::record_list_item(ui, label, enabled);
    clicked
}

fn draw_virtual_occurrence_menu(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserOccurrence,
    top_level_ready: bool,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let _ = crate::accessibility::menu_item_enabled(ui, "Open", false);
    let _ = crate::accessibility::menu_item_enabled(ui, "Copy", top_level_ready);
    let _ = crate::accessibility::menu_item_enabled(ui, "Add to New Folder", top_level_ready);
    if let Some(_comp) = ui.begin_menu("Component") {
        let _ = crate::accessibility::menu_item_enabled(ui, "Substitute", false);
    }
    crate::accessibility::record_list_item(ui, "Component", true);
    let _ = crate::accessibility::menu_item_enabled(ui, "Substitute", false);
    draw_bom_structure_submenu(ui, row, top_level_ready, actions);
    let _ = crate::accessibility::menu_item_enabled(ui, "Component Settings", top_level_ready);
    if menu_item_sel_en(ui, "Suppress", row.suppressed, top_level_ready) {
        view.occurrence_suppression.request(
            state.document.unwrap_or(0),
            row.path.clone(),
            !row.suppressed,
        );
    }
    if crate::accessibility::menu_item_enabled(ui, "Properties", top_level_ready) {
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::OpenOccurrenceProperties {
                path: row.path.clone(),
            },
        ));
    }
}

fn draw_bom_structure_submenu(
    ui: &Ui,
    row: &GuiBrowserOccurrence,
    enabled: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let sub = ui.begin_menu_with_enabled("BOM Structure", enabled);
    crate::accessibility::record_list_item(ui, "BOM Structure", enabled);
    let Some(_sub) = sub else {
        return;
    };
    let overridden =
        !row.bom_override.trim().is_empty() && !row.bom_override.eq_ignore_ascii_case("Default");
    let default_name = if row.bom_default.trim().is_empty() {
        "Normal"
    } else {
        row.bom_default.trim()
    };
    let default_label = if overridden {
        "Default".to_owned()
    } else {
        format!("Default ({default_name})")
    };
    if crate::accessibility::menu_item_selected(ui, &default_label, !overridden) {
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::SetOccurrenceBomStructure {
                path: row.path.clone(),
                structure: String::new(),
            },
        ));
    }
    if crate::accessibility::menu_item_selected(
        ui,
        "Reference",
        overridden && row.bom_override.eq_ignore_ascii_case("Reference"),
    ) {
        actions.push(GuiShellAction::AssemblyInPlace(
            GuiAssemblyInPlaceAction::SetOccurrenceBomStructure {
                path: row.path.clone(),
                structure: "Reference".to_owned(),
            },
        ));
    }
}
