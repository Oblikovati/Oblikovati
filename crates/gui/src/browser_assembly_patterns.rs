// SPDX-License-Identifier: GPL-2.0-only
//! Model browser tree rendering and context menus for assembly component patterns.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{
    GuiAssemblyPatternAction, GuiBrowserComponentPattern, GuiBrowserComponentPatternElement,
    GuiCommandState, GuiModelBrowser, GuiShellAction,
};
use imgui::{MouseButton, StyleColor, Ui};

pub(super) fn draw_component_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    patterns: &[GuiBrowserComponentPattern],
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    for pattern in patterns {
        let _id = ui.push_id(format!("assembly-pattern-{}", pattern.id));
        let token = ui
            .tree_node_config(&pattern.name)
            .open_on_arrow(true)
            .default_open(false)
            .push();
        crate::accessibility::record_tree_item(ui, &pattern.name, true);
        if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
            actions.push(GuiShellAction::AssemblyPattern(
                GuiAssemblyPatternAction::OpenEdit(pattern.id),
            ));
        }
        pattern_context_menu(ui, state, pattern, actions);
        if let Some(_node) = token {
            for element in &pattern.elements {
                draw_pattern_element(ui, state, browser, pattern.id, element, view, actions);
            }
        }
    }
}

fn pattern_context_menu(
    ui: &Ui,
    state: &GuiCommandState,
    pattern: &GuiBrowserComponentPattern,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_popup_context_item() else {
        return;
    };
    let ready = !state.transaction_open;
    if crate::accessibility::menu_item_enabled(ui, "Edit", ready) {
        actions.push(GuiShellAction::AssemblyPattern(
            GuiAssemblyPatternAction::OpenEdit(pattern.id),
        ));
    }
    ui.menu_item_config("Visibility")
        .selected(true)
        .enabled(false)
        .build();
    crate::accessibility::record_list_item(ui, "Visibility", false);
}

fn draw_pattern_element(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    pattern_id: u64,
    element: &GuiBrowserComponentPatternElement,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let _id = ui.push_id(format!("pattern-{pattern_id}-el-{}", element.index));
    let _muted = element
        .suppressed
        .then(|| ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled)));
    if element.independent {
        ui.selectable_config(&element.name).build();
        crate::accessibility::record_tree_item(ui, &element.name, !element.suppressed);
        element_context_menu(ui, state, pattern_id, element, actions);
        return;
    }
    let token = ui
        .tree_node_config(&element.name)
        .open_on_arrow(true)
        .default_open(false)
        .push();
    crate::accessibility::record_tree_item(ui, &element.name, !element.suppressed);
    element_context_menu(ui, state, pattern_id, element, actions);
    if let Some(_node) = token
        && let Some(occ) = &element.occurrence
    {
        super::browser_occurrences::draw_occurrences(
            ui,
            state,
            browser,
            std::slice::from_ref(occ),
            None,
            view,
            actions,
        );
    }
}

fn element_context_menu(
    ui: &Ui,
    state: &GuiCommandState,
    pattern_id: u64,
    element: &GuiBrowserComponentPatternElement,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_popup_context_item() else {
        return;
    };
    let ready = !state.transaction_open;
    let suppress_enabled = ready && !element.independent;
    let suppress_clicked = ui
        .menu_item_config("Suppress")
        .selected(element.suppressed)
        .enabled(suppress_enabled)
        .build();
    crate::accessibility::record_list_item(ui, "Suppress", suppress_enabled);
    if suppress_clicked {
        actions.push(GuiShellAction::AssemblyPattern(
            GuiAssemblyPatternAction::SetElementSuppressed {
                pattern_id,
                element_index: element.index,
                suppressed: !element.suppressed,
            },
        ));
    }
    if !element.suppressed {
        let ind_enabled = ready && !element.independent;
        let ind_clicked = ui
            .menu_item_config("Independent")
            .selected(element.independent)
            .enabled(ind_enabled)
            .build();
        crate::accessibility::record_list_item(ui, "Independent", ind_enabled);
        if ind_clicked {
            actions.push(GuiShellAction::AssemblyPattern(
                GuiAssemblyPatternAction::SetElementIndependent {
                    pattern_id,
                    element_index: element.index,
                },
            ));
        }
    }
}
