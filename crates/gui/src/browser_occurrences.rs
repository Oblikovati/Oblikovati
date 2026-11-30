// SPDX-License-Identifier: GPL-2.0-only
//! Model browser tree rendering and context menu for assembly occurrences.
use crate::{GuiBrowserOccurrence, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::{StyleColor, Ui};

pub(super) fn draw_occurrences(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    rows: &[GuiBrowserOccurrence],
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, row) in rows.iter().enumerate() {
        let _id = ui.push_id(format!("occurrence-{index}"));
        let _muted = (row.suppressed || row.hidden).then(|| {
            ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled))
        });
        if row.virtual_ {
            occurrence_leaf(ui, state, browser, row, actions);
        } else {
            occurrence_branch(ui, state, browser, row, expansion, actions);
        }
    }
}

fn occurrence_leaf(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    row: &GuiBrowserOccurrence,
    actions: &mut Vec<GuiShellAction>,
) {
    let selected = browser.selected_occurrence.as_ref() == Some(&row.path);
    if ui.selectable_config(&row.name).selected(selected).build() {
        select_occurrence(state, row, actions);
    }
    occurrence_menu(ui, state, row, actions);
    occurrence_badges(ui, row);
}

fn occurrence_branch(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    row: &GuiBrowserOccurrence,
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    let selected = browser.selected_occurrence.as_ref() == Some(&row.path);
    let force_open = state
        .assembly_constraint
        .as_ref()
        .is_some_and(|ac| ac.expanded_occurrences.iter().any(|name| name == &row.name));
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
    if ui.is_item_clicked() && !ui.is_item_toggled_open() {
        select_occurrence(state, row, actions);
    }
    occurrence_menu(ui, state, row, actions);
    occurrence_badges(ui, row);
    if let Some(_node) = token {
        if row.children.is_empty() {
            let reps = ui.tree_node_config("Representations").default_open(true);
            let reps_token = match expansion {
                Some(open) => reps.opened(open, imgui::Condition::Always).push(),
                None => reps.push(),
            };
            if let Some(_reps) = reps_token {
                ui.text_disabled("Model State: Primary");
            }
            crate::browser_assembly_relationships::draw_occurrence_origin(
                ui, state, &row.name, expansion, actions,
            );
            crate::browser_assembly_relationships::draw_occurrence_ucs(
                ui, state, &row.name, actions,
            );
        } else {
            draw_occurrences(ui, state, browser, &row.children, expansion, actions);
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
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_popup_context_item() else {
        return;
    };
    let top_level_ready = row.path.len() == 1 && !state.transaction_open;
    if ui
        .menu_item_config("Visibility")
        .selected(!row.hidden)
        .enabled(top_level_ready)
        .build()
    {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SetOccurrenceVisible {
                path: row.path.clone(),
                visible: row.hidden,
            },
        });
    }
    if ui
        .menu_item_config("Grounded")
        .selected(row.grounded)
        .enabled(top_level_ready)
        .build()
    {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SetOccurrenceGrounded {
                path: row.path.clone(),
                grounded: !row.grounded,
            },
        });
    }
    let label = if row.suppressed {
        "Unsuppress"
    } else {
        "Suppress"
    };
    if ui.menu_item_config(label).enabled(top_level_ready).build() {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::SetOccurrenceSuppressed {
                path: row.path.clone(),
                suppressed: !row.suppressed,
            },
        });
    }
}
