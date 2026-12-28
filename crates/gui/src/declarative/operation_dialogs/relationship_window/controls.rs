// SPDX-License-Identifier: GPL-2.0-only
//! The tabs, the types, the selections, the value, and the solutions of a constraint.

use super::super::rows::toggle;
use super::{GuiConstraintDraft, GuiConstraintKind, GuiConstraintTab, GuiRelationshipWindow};
use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi;
use imgui::Ui;

const FIELD_WIDTH: f32 = 150.;
const SELECTION_MENU: &str = "##selection-menu";
const VALUE_MENU: &str = "##value-menu";

pub(super) fn draw(ui: &Ui, window: &GuiRelationshipWindow, draft: &mut GuiConstraintDraft) {
    let is_new = window.editing.is_none();
    tab_row(ui, is_new, draft);
    ui.separator();
    type_row(ui, is_new, draft);
    selections(ui, draft);
    solutions(ui, draft);
    value(ui, draft);
    ui.check_row("Suppress", &mut draft.suppressed);
    ui.same_line();
    let _preview_disabled = ui.begin_disabled(draft.suppressed);
    ui.check_row("Preview", &mut draft.preview);
}

/// A constraint that exists keeps its type, thus the other buttons are off.
fn tab_row(ui: &Ui, is_new: bool, draft: &mut GuiConstraintDraft) {
    row(ui, GuiConstraintTab::ALL.iter(), |(tab, label)| {
        let active = draft.kind.tab() == *tab;
        if toggle(ui, label, active, is_new || active) && !active {
            draft.choose_kind(first_kind(*tab));
        }
    });
}

fn type_row(ui: &Ui, is_new: bool, draft: &mut GuiConstraintDraft) {
    let tab = draft.kind.tab();
    // One type needs no button when its name is the name of the tab.
    if !matches!(tab, GuiConstraintTab::Assembly | GuiConstraintTab::Motion) {
        return;
    }
    let kinds = GuiConstraintKind::ALL.iter();
    let kinds = kinds.filter(|(_, own, _)| *own == tab);
    row(ui, kinds, |(kind, _, label)| {
        let active = draft.kind == *kind;
        let label = format!("{label}##type");
        if toggle(ui, &label, active, is_new || active) && !active {
            draft.choose_kind(*kind);
        }
    });
}

fn first_kind(tab: GuiConstraintTab) -> GuiConstraintKind {
    let mut kinds = GuiConstraintKind::ALL.iter();
    let first = kinds.find(|(_, own, _)| *own == tab);
    first.map_or(GuiConstraintKind::Mate, |(kind, ..)| *kind)
}

fn row<T>(ui: &Ui, items: impl Iterator<Item = T>, mut draw: impl FnMut(T)) {
    for (index, item) in items.enumerate() {
        if index > 0 {
            ui.same_line();
        }
        draw(item);
    }
}

impl GuiConstraintDraft {
    /// Another type starts with its own value; the selections stay, and the host checks them.
    fn choose_kind(&mut self, kind: GuiConstraintKind) {
        self.kind = kind;
        self.solution = 0;
        self.value = kind.value().map_or("", |(.., text)| text).to_owned();
        self.sides[2].clear();
        self.active = self.active.min(1);
        if !kind.has_limits() {
            (self.maximum, self.minimum, self.resting) = (None, None, false);
        }
    }

    /// The third selection belongs to one solution of an angle only.
    fn choose_solution(&mut self, solution: usize) {
        self.solution = solution;
        let needed = self.kind.needed(solution);
        if needed < 3 {
            self.sides[2].clear();
        }
        self.active = self.active.min(needed - 1);
        if needed == 3 && self.sides[..2].iter().all(|side| !side.is_empty()) {
            self.active = 2;
        }
        if !self.kind.has_limits_for(solution) {
            (self.maximum, self.minimum, self.resting) = (None, None, false);
        }
    }
}

fn selections(ui: &Ui, draft: &mut GuiConstraintDraft) {
    ui.plain_text("Selections");
    let needed = draft.kind.needed(draft.solution);
    for index in 0..draft.kind.selectors() {
        ui.same_line();
        let label = format!("{}##selection", index + 1);
        if toggle(ui, &label, draft.active == index, index < needed) {
            draft.active = index;
            draft.sides[index].clear();
        }
        if index == 1 {
            ui.same_line();
            selection_menu(ui, draft);
        }
    }
    selected_names(ui, draft);
}

pub(super) fn selected_names(ui: &Ui, draft: &GuiConstraintDraft) {
    for (index, side) in draft.sides.iter().enumerate() {
        let names: Vec<&str> = side.iter().map(|side| side.label.as_str()).collect();
        match names.as_slice() {
            [] => {}
            [name] if !(draft.multiselect && index == 1) => {
                ui.plain_text(format!("{}: {name}", index + 1));
            }
            names => ui.plain_text(format!("{}: Selections ({})", index + 1, names.len())),
        }
    }
}

fn selection_menu(ui: &Ui, draft: &mut GuiConstraintDraft) {
    if widget_abi::button(ui, "v##selection", [0.; 2]) {
        ui.open_popup(SELECTION_MENU);
    }
    let Some(_menu) = ui.popup_menu(SELECTION_MENU) else {
        return;
    };
    for (label, several) in [("Single Selection", false), ("Multiselect", true)] {
        let item = ui.menu_row_config(label);
        if item.selected(draft.multiselect == several).build() {
            draft.multiselect = several;
            draft.active = 1;
            if !several {
                draft.sides[1].truncate(1);
            }
        }
    }
}

fn solutions(ui: &Ui, draft: &mut GuiConstraintDraft) {
    let names = draft.kind.solutions();
    if names.is_empty() {
        return;
    }
    ui.plain_text("Solution");
    ui.same_line();
    row(ui, names.iter().enumerate(), |(index, name)| {
        let label = format!("{name}##solution");
        if toggle(ui, &label, draft.solution == index, true) {
            draft.choose_solution(index);
        }
    });
}

fn value(ui: &Ui, draft: &mut GuiConstraintDraft) {
    let Some((caption, _, start)) = draft.kind.value() else {
        return;
    };
    let has_limits = draft.maximum.is_some() || draft.minimum.is_some();
    let enabled = !has_limits || draft.resting;
    ui.plain_text(caption);
    ui.same_line();
    let _disabled = ui.begin_disabled(!enabled);
    ui.set_next_item_width(FIELD_WIDTH);
    ui.input_text("##relationship-value", &mut draft.value)
        .build();
    record_input(ui, caption, &draft.value, enabled);
    ui.same_line();
    if widget_abi::button(ui, &format!("{caption} Menu"), [0.; 2]) {
        ui.open_popup(VALUE_MENU);
    }
    drop(_disabled);
    draw_value_menu(ui, start, &mut draft.value);
}

fn draw_value_menu(ui: &Ui, start: &str, value: &mut String) {
    let Some(_menu) = ui.popup_menu(VALUE_MENU) else {
        return;
    };
    for label in ["Measure", "Select Feature Dimension", "Parameters"] {
        ui.menu_row_config(label).enabled(false).build();
    }
    ui.separator();
    if ui.menu_row(start) {
        start.clone_into(value);
    }
}
