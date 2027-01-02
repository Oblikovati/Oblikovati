// SPDX-License-Identifier: GPL-2.0-only
//! Staged edits for radial and overflow commands.
use super::{RibbonCustomization, marking_environment};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::{
    types::ScreenQuadrant,
    wire::{MarkingMenuItem, MarkingMenuView, SetMarkingMenuArgs},
};
use oblikovati_command_core::{
    MarkingMenuDisplay, MarkingMenuOverflow, MarkingMenuStyle, MarkingMenus,
};

const STYLES: [(MarkingMenuStyle, &str); 3] = [
    (MarkingMenuStyle::IconAndText, "Show Icon and Text"),
    (MarkingMenuStyle::IconOnly, "Show Icon Only"),
    (MarkingMenuStyle::TextOnly, "Show Text Only"),
];
const OVERFLOW: [(MarkingMenuOverflow, &str); 3] = [
    (MarkingMenuOverflow::Full, "Full Menu"),
    (MarkingMenuOverflow::RadialOnly, "Radial Menu Only"),
    (MarkingMenuOverflow::Short, "Short Menu"),
];
#[path = "marking_search.rs"]
mod marking_search;
#[cfg(test)]
#[path = "tabs_coverage_tests.rs"]
mod tabs_coverage_tests;
const LOCATIONS: [&str; 8] = [
    "North",
    "North East",
    "East",
    "South East",
    "South",
    "South West",
    "West",
    "North West",
];

impl RibbonCustomization {
    /// Forget the choices of the last time that the dialog was open.
    pub(super) fn reset_marking(&mut self) {
        self.marking_draft = None;
        self.marking_base = None;
        self.marking_environment = None;
        self.marking_search.clear();
        self.marking_conflict = false;
        self.marking_selector_open = false;
    }

    pub(super) fn sync_marking(&mut self, state: &crate::GuiCommandState) {
        let Some(menus) = state.marking_menus.as_deref() else {
            return;
        };
        self.marking_environment
            .get_or_insert_with(|| marking_environment::for_context(state.authoring));
        let display = MarkingMenuDisplay {
            classic: state.sketch_classic_menu,
            ..state.marking_menu_display
        };
        if self.marking_draft.is_none() || !self.marking_changed() {
            return self.reset_marking_state(menus, display);
        }
        self.reconcile_marking_conflict(menus, display);
    }

    fn reconcile_marking_conflict(&mut self, menus: &MarkingMenus, display: MarkingMenuDisplay) {
        if self.marking_draft.as_ref() == Some(menus) && self.marking_display_draft == display {
            self.marking_base = Some(menus.clone());
            self.marking_display_base = display;
            self.marking_conflict = false;
        } else {
            self.marking_conflict =
                self.marking_base.as_ref() != Some(menus) || self.marking_display_base != display;
        }
    }

    fn reset_marking_state(&mut self, menus: &MarkingMenus, display: MarkingMenuDisplay) {
        self.marking_draft = Some(menus.clone());
        self.marking_base = Some(menus.clone());
        self.marking_display_draft = display;
        self.marking_display_base = display;
        self.marking_conflict = false;
    }
    pub(super) fn marking_changed(&self) -> bool {
        self.marking_draft
            .as_ref()
            .zip(self.marking_base.as_ref())
            .is_some_and(|(draft, base)| {
                draft != base || self.marking_display_draft != self.marking_display_base
            })
    }
    pub(super) fn submit_marking(&self, actions: &mut Vec<crate::GuiShellAction>) -> bool {
        if !self.marking_changed() || self.marking_conflict {
            return false;
        }
        let Some((draft, base)) = self.marking_draft.as_ref().zip(self.marking_base.as_ref())
        else {
            return false;
        };
        let changed: Vec<_> = draft
            .all()
            .into_iter()
            .filter(|menu| base.get(menu.environment) != *menu)
            .collect();
        actions.push(marking_submit_action(
            changed,
            self.marking_display_draft,
            self.marking_display_draft == self.marking_display_base,
        ));
        true
    }
    pub(super) fn finish_apply(&mut self) {
        if self.close_after_apply && !self.keyboard_changed() && !self.marking_changed() {
            self.open.set_open(false);
            self.close_after_apply = false;
        }
    }
    pub(super) fn marking_editor(&mut self, ui: &Ui) {
        let (Some(menus), Some(env)) = (&mut self.marking_draft, &mut self.marking_environment)
        else {
            return ui.plain_text("Marking menu is unavailable.");
        };
        self.marking_selector_open |= marking_environment::selector(ui, env);
        self.marking_selector_open |= marking_environment::sub_environment_selector(ui, *env);
        let mut menu = menus.get(*env);
        let original = menu.clone();
        self.marking_selector_open |= draw_marking_groups(
            ui,
            &mut self.marking_search,
            &mut menu,
            crate::marking_commands(*env),
        );
        apply_marking_menu_edit(ui, menus, menu, &original);
        self.draw_marking_display_controls(ui);
    }

    fn draw_marking_display_controls(&mut self, ui: &Ui) {
        ui.same_line();
        ui.check_row(
            "Use Classic Context Menu",
            &mut self.marking_display_draft.classic,
        );
        self.marking_selector_open |= marking_selector(
            ui,
            "Marking Menu Style",
            &mut self.marking_display_draft.style,
            &STYLES,
        );
        self.marking_selector_open |= marking_selector(
            ui,
            "Overflow Menu",
            &mut self.marking_display_draft.overflow,
            &OVERFLOW,
        );
    }
}

fn marking_submit_action(
    changed: Vec<MarkingMenuView>,
    display: MarkingMenuDisplay,
    same_display: bool,
) -> crate::GuiShellAction {
    match (changed.as_slice(), same_display) {
        ([menu], true) => {
            crate::GuiShellAction::SetMarkingMenu(SetMarkingMenuArgs { menu: menu.clone() })
        }
        _ => crate::GuiShellAction::SetMarkingMenuPreferences(changed, display),
    }
}

fn draw_marking_groups(
    ui: &Ui,
    search: &mut String,
    menu: &mut MarkingMenuView,
    commands: &[(&str, &str)],
) -> bool {
    ui.group(|| {
        for (slot, label) in LOCATIONS.into_iter().enumerate() {
            slot_editor(ui, menu, slot as u8, label, commands);
        }
    });
    ui.same_line();
    let mut open = false;
    ui.group(|| {
        open |= marking_search::editor(ui, search, menu, commands);
        super::marking_overflow::editor(ui, menu, commands);
    });
    open
}

fn apply_marking_menu_edit(
    ui: &Ui,
    menus: &mut MarkingMenus,
    mut menu: MarkingMenuView,
    original: &MarkingMenuView,
) {
    if ui.push_button("Restore Default") {
        menu = MarkingMenus::default().get(original.environment);
    }
    if menu != *original {
        menus
            .set(menu)
            .expect("the editor supplies unique marking-menu locations");
    }
}

fn marking_selector<T: Copy + Eq>(
    ui: &Ui,
    label: &str,
    value: &mut T,
    choices: &[(T, &str)],
) -> bool {
    let Some((_, preview)) = choices.iter().find(|(choice, _)| choice == value) else {
        return false;
    };
    ui.set_next_item_width(190.);
    let Some(_combo) = ui.drop_list(label, preview).open() else {
        return false;
    };
    draw_marking_choices(ui, value, choices);
    true
}

fn draw_marking_choices<T: Copy + Eq>(ui: &Ui, value: &mut T, choices: &[(T, &str)]) {
    for &(choice, name) in choices {
        if ui
            .choice_row_config(name)
            .selected(choice == *value)
            .build()
        {
            *value = choice;
        }
    }
}

fn slot_editor(
    ui: &Ui,
    menu: &mut MarkingMenuView,
    slot: u8,
    label: &str,
    commands: &[(&str, &str)],
) {
    let preview = slot_preview(menu, slot, commands);
    ui.set_next_item_width(200.);
    let id = format!("{label}##marking-slot-{slot}");
    if let Some(_combo) = ui.drop_list(id, preview).open() {
        draw_slot_choices(ui, menu, slot, commands);
    }
}

fn draw_slot_choices(ui: &Ui, menu: &mut MarkingMenuView, slot: u8, commands: &[(&str, &str)]) {
    if ui.choice_row("None") {
        replace_slot(menu, slot, "");
    }
    for &(id, name) in commands {
        if ui.choice_row(name) {
            replace_slot(menu, slot, id);
        }
    }
}

fn slot_preview<'a>(
    menu: &'a MarkingMenuView,
    slot: u8,
    commands: &[(&'a str, &'a str)],
) -> &'a str {
    let current = menu
        .quadrants
        .iter()
        .flatten()
        .find(|item| item.quadrant.0 == slot)
        .map_or("", |item| item.command_id.as_str());
    if current.is_empty() {
        "None"
    } else {
        command_label(current, commands)
    }
}
pub(super) fn command_label<'a>(id: &'a str, commands: &[(&'a str, &'a str)]) -> &'a str {
    commands
        .iter()
        .find_map(|&(key, name)| (id == key).then_some(name))
        .unwrap_or(id)
}
fn replace_slot(menu: &mut MarkingMenuView, slot: u8, command: &str) {
    let slots = menu.quadrants.get_or_insert_default();
    slots.retain(|item| item.quadrant.0 != slot);
    if !command.is_empty() {
        slots.push(MarkingMenuItem {
            quadrant: ScreenQuadrant(slot),
            command_id: command.into(),
        });
    }
    slots.sort_by_key(|item| item.quadrant.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types;
    #[test]
    fn slot_edit_preserves_other_slots_and_stages_a_valid_menu() {
        let mut menu =
            oblikovati_command_core::MarkingMenus::default().get(types::SKETCH_ENVIRONMENT);
        let original = menu.quadrants.clone().unwrap();
        replace_slot(&mut menu, 0, "Sketch.Rectangle");
        assert_eq!(menu.quadrants.as_ref().unwrap().len(), original.len());
        assert_eq!(
            menu.quadrants.as_ref().unwrap()[0].command_id,
            "Sketch.Rectangle"
        );
        assert!(
            oblikovati_command_core::MarkingMenus::default()
                .set(menu)
                .is_ok()
        );
    }
}
