// SPDX-License-Identifier: GPL-2.0-only
use super::RibbonCustomization;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::wire::BindingInfo;

const CATEGORIES: [&str; 4] = ["All", "Application", "View", "Sketch"];
const COMMAND_TYPES: [&str; 3] = ["All", "Built-in", "Command"];

impl RibbonCustomization {
    pub(super) fn reset_keyboard(&mut self) {
        self.keyboard_draft = None;
        self.keyboard_base = None;
        self.keyboard_selected = None;
        self.keyboard_error = None;
        self.keyboard_conflict = false;
        self.keyboard_search.clear();
        self.keyboard_category = 0;
        self.keyboard_kind = 0;
    }

    pub(super) fn sync_keyboard(&mut self, commands: &crate::GuiCommandState) {
        let Some(current) = commands.keymap.as_deref() else {
            return;
        };
        let prefs = current.preferences();
        if self.keyboard_draft.is_none() || !self.keyboard_changed() {
            self.keyboard_draft = Some(current.clone());
            self.keyboard_base = Some(prefs);
            self.keyboard_conflict = false;
        } else if self
            .keyboard_draft
            .as_ref()
            .is_some_and(|d| d.preferences() == prefs)
        {
            self.keyboard_base = Some(prefs);
            self.keyboard_conflict = false;
        } else {
            self.keyboard_conflict = self.keyboard_base.as_ref().is_some_and(|b| *b != prefs);
        }
    }
    pub(super) fn keyboard_changed(&self) -> bool {
        self.keyboard_draft
            .as_ref()
            .zip(self.keyboard_base.as_ref())
            .is_some_and(|(draft, base)| draft.preferences() != *base)
    }
    pub(super) fn submit_keyboard(&self, actions: &mut Vec<crate::GuiShellAction>) -> bool {
        if !self.keyboard_changed() || self.keyboard_conflict {
            return false;
        }
        if let Some(draft) = &self.keyboard_draft {
            actions.push(crate::GuiShellAction::SetKeymap(draft.preferences()));
            return true;
        }
        false
    }
    pub(super) fn keyboard_catalog(&mut self, ui: &Ui) {
        let Some(draft) = &self.keyboard_draft else {
            return ui.plain_text("Keyboard shortcuts are unavailable.");
        };
        let (bindings, default_aliases) = (draft.catalog(), draft.default_aliases());
        self.keyboard_filters(ui);
        self.keyboard_table(ui, &bindings);
        self.keyboard_footer(ui, &bindings, default_aliases);
        self.keyboard_editor(ui);
    }

    fn keyboard_filters(&mut self, ui: &Ui) {
        ui.plain_text("Keyboard shortcuts");
        ui.set_next_item_width(130.);
        ui.drop_list("Categories", CATEGORIES[self.keyboard_category])
            .choose(&mut self.keyboard_category, &CATEGORIES);
        ui.same_line();
        ui.set_next_item_width(130.);
        ui.drop_list("Command type", COMMAND_TYPES[self.keyboard_kind])
            .choose(&mut self.keyboard_kind, &COMMAND_TYPES);
        ui.set_next_item_width(260.);
        ui.input_text("Search commands", &mut self.keyboard_search)
            .build();
        ui.tell_field("Search commands", &self.keyboard_search);
        ui.same_line();
        if ui.small_push_button("Clear") {
            self.keyboard_search.clear();
        }
    }

    fn keyboard_table(&mut self, ui: &Ui, bindings: &[BindingInfo]) {
        ui.child_window("##keyboard-list")
            .size([0., 190.])
            .border(true)
            .build(|| self.keyboard_table_columns(ui, bindings));
    }

    fn keyboard_table_columns(&mut self, ui: &Ui, bindings: &[BindingInfo]) {
        ui.columns(4, "##keyboard-columns", true);
        for title in ["Keys", "Command Name", "Type", "Category"] {
            ui.plain_text(title);
            ui.next_column();
        }
        ui.separator();
        let rows = filtered(
            bindings,
            &self.keyboard_search,
            self.keyboard_category,
            self.keyboard_kind,
        );
        for binding in rows {
            self.keyboard_binding_row(ui, binding);
        }
        ui.columns(1, "##keyboard-columns-end", false);
    }

    fn keyboard_binding_row(&mut self, ui: &Ui, binding: &BindingInfo) {
        let sel = self.keyboard_selected.as_deref() == Some(&binding.action_id);
        let a = ui
            .choice_row_config(format!("{}##{}", binding.chord, binding.action_id))
            .selected(sel)
            .build();
        ui.next_column();
        let b = ui
            .choice_row_config(format!(
                "{}##name-{}",
                binding.display_name, binding.action_id
            ))
            .selected(sel)
            .build();
        if a || b {
            self.select_keyboard_binding(binding);
        }
        ui.next_column();
        for value in [&binding.kind, &category(binding)] {
            ui.plain_text(value);
            ui.next_column();
        }
    }

    fn select_keyboard_binding(&mut self, binding: &BindingInfo) {
        self.keyboard_selected = Some(binding.action_id.clone());
        self.keyboard_chord = binding.chord.clone();
        self.keyboard_alias = binding.alias.clone();
        self.keyboard_error = None;
    }

    fn keyboard_footer(&mut self, ui: &Ui, bindings: &[BindingInfo], mut default_aliases: bool) {
        if ui.check_row(
            "Use default multi-character command aliases",
            &mut default_aliases,
        ) && let Some(draft) = &mut self.keyboard_draft
        {
            draft.enable_default_aliases(default_aliases);
            self.close_after_apply = false;
        }
        if ui.push_button("Reset All Keys") {
            self.reset_all_keyboard_chords();
        }
        ui.same_line();
        if ui.push_button("Copy to Clipboard") {
            ui.set_clipboard_text(clipboard_table(bindings));
        }
    }

    fn reset_all_keyboard_chords(&mut self) {
        if let Some(draft) = &mut self.keyboard_draft {
            draft.reset_all_chords();
        }
        if let Some(id) = self.keyboard_selected.clone() {
            self.refresh_keyboard_fields(&id);
        }
        self.close_after_apply = false;
    }

    fn keyboard_editor(&mut self, ui: &Ui) {
        let Some(id) = self.keyboard_selected.clone() else {
            return;
        };
        ui.input_text("Shortcut", &mut self.keyboard_chord).build();
        ui.tell_field("Shortcut", &self.keyboard_chord);
        ui.input_text("Alias", &mut self.keyboard_alias).build();
        ui.tell_field("Alias", &self.keyboard_alias);
        ui.muted_text("Type the alias in the Command Window to start the command.");
        self.keyboard_editor_buttons(ui, &id);
        if let Some(error) = &self.keyboard_error {
            ui.plain_text_wrapped(error);
        }
    }

    fn keyboard_editor_buttons(&mut self, ui: &Ui, id: &str) {
        if ui.push_button("Set binding") {
            self.keyboard_error = self.stage_binding(id).err();
            self.close_after_apply = false;
        }
        ui.same_line();
        if ui.push_button("Reset binding") {
            self.keyboard_error = self.keyboard_draft.as_mut().and_then(|d| d.reset(id).err());
            if self.keyboard_error.is_none() {
                self.refresh_keyboard_fields(id);
            }
            self.close_after_apply = false;
        }
    }
    fn stage_binding(&mut self, id: &str) -> Result<(), String> {
        let Some(draft) = &mut self.keyboard_draft else {
            return Err("keyboard draft: expected an active keymap".into());
        };
        let mut candidate = draft.clone();
        candidate.set_chord(id, &self.keyboard_chord)?;
        candidate.set_alias(id, &self.keyboard_alias)?;
        *draft = candidate;
        Ok(())
    }
    fn refresh_keyboard_fields(&mut self, id: &str) {
        let binding = self.keyboard_draft.as_ref().and_then(|draft| {
            draft
                .catalog()
                .into_iter()
                .find(|binding| binding.action_id == id)
        });
        if let Some(binding) = binding {
            self.keyboard_chord = binding.chord;
            self.keyboard_alias = binding.alias;
        }
    }
}
fn category(binding: &BindingInfo) -> String {
    if binding.action_id.starts_with("view.") {
        "View".into()
    } else if binding.action_id.starts_with("Sketch") {
        "Sketch".into()
    } else {
        "Application".into()
    }
}
fn filtered<'a>(
    bindings: &'a [BindingInfo],
    query: &str,
    selected_category: usize,
    selected_kind: usize,
) -> Vec<&'a BindingInfo> {
    let query = query.trim().to_lowercase();
    let mut result: Vec<_> = bindings
        .iter()
        .filter(|b| matches_binding(b, &query, selected_category, selected_kind))
        .collect();
    result.sort_by_key(|binding| binding.display_name.to_lowercase());
    result
}

fn matches_binding(b: &BindingInfo, query: &str, cat: usize, kind: usize) -> bool {
    let text =
        b.display_name.to_lowercase().contains(query) || b.alias.to_lowercase().contains(query);
    let in_cat = match cat {
        1 => category(b) == "Application",
        2 => category(b) == "View",
        3 => category(b) == "Sketch",
        _ => true,
    };
    let in_kind = match kind {
        1 => b.kind == "builtin",
        2 => b.kind == "command",
        _ => true,
    };
    text && in_cat && in_kind
}
fn clipboard_table(bindings: &[BindingInfo]) -> String {
    let mut rows = vec!["Keys\tCommand Name\tType\tCategory".to_owned()];
    rows.extend(filtered(bindings, "", 0, 0).into_iter().map(|binding| {
        format!(
            "{}\t{}\t{}\t{}",
            binding.chord,
            binding.display_name,
            binding.kind,
            category(binding)
        )
    }));
    rows.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reopening_customize_resets_keyboard_filters() {
        let mut dialog = RibbonCustomization {
            keyboard_search: "undo".into(),
            keyboard_category: 1,
            keyboard_kind: 2,
            ..Default::default()
        };
        dialog.open(crate::ribbon::RibbonTab::Tools);
        assert!(dialog.keyboard_search.is_empty());
        assert_eq!(dialog.keyboard_category, 0);
        assert_eq!(dialog.keyboard_kind, 0);
    }
    #[test]
    fn search_uses_actual_names_and_aliases_in_alphabetical_order() {
        let bindings = vec![
            BindingInfo {
                display_name: "Undo".into(),
                alias: "Reverse".into(),
                ..Default::default()
            },
            BindingInfo {
                display_name: "Redo".into(),
                ..Default::default()
            },
        ];
        assert_eq!(filtered(&bindings, "", 0, 0)[0].display_name, "Redo");
        assert_eq!(filtered(&bindings, "REV", 0, 0)[0].display_name, "Undo");
        assert!(filtered(&bindings, "pattern", 0, 0).is_empty());
    }
    #[test]
    fn filters_and_clipboard_use_real_catalog_values() {
        let bindings = oblikovati_command_core::Keymap::desktop_defaults()
            .unwrap()
            .catalog();
        assert_eq!(filtered(&bindings, "home", 2, 1).len(), 1);
        assert!(filtered(&bindings, "home", 1, 1).is_empty());
        // F8 and F9 of a 2D sketch, and F8 and F9 of a 3D sketch (#4431).
        assert_eq!(filtered(&bindings, "constraints", 3, 2).len(), 4);
        let table = clipboard_table(&bindings);
        assert!(table.contains("Ctrl+Z\tUndo\tbuiltin\tApplication"));
        let names: Vec<_> = table
            .lines()
            .skip(1)
            .map(|row| row.split('\t').nth(1).unwrap())
            .collect();
        assert_eq!(
            names,
            filtered(&bindings, "", 0, 0)
                .iter()
                .map(|row| row.display_name.as_str())
                .collect::<Vec<_>>()
        );
    }
    #[test]
    fn binding_edits_are_staged_and_acknowledged_by_owner_state() {
        let original = oblikovati_command_core::Keymap::desktop_defaults().unwrap();
        let mut dialog = RibbonCustomization::default();
        dialog.open.set_open(true);
        let mut state = crate::GuiCommandState {
            keymap: Some(original.clone().into()),
            ..Default::default()
        };
        dialog.sync_keyboard(&state);
        dialog.keyboard_chord = "Ctrl+U".into();
        dialog.keyboard_alias = "undo".into();
        dialog.stage_binding("edit.undo").unwrap();
        assert!(dialog.keyboard_changed());
        assert_eq!(original.catalog()[0].chord, "Ctrl+Z");
        let mut actions = Vec::new();
        assert!(dialog.submit_keyboard(&mut actions));
        let crate::GuiShellAction::SetKeymap(preferences) = &actions[0] else {
            panic!("expected keymap action")
        };
        let mut applied = original;
        applied.restore_saved(&preferences.delta).unwrap();
        state.keymap = Some(applied.into());
        dialog.close_after_apply = true;
        dialog.sync_keyboard(&state);
        dialog.finish_apply();
        assert!(!dialog.keyboard_changed());
        assert!(!dialog.open.is_open());
    }
    #[test]
    fn a_binding_edit_changes_the_shortcut_and_the_alias() {
        let mut original = oblikovati_command_core::Keymap::desktop_defaults().unwrap();
        original.set_alias("view.pan", "move").unwrap();
        let mut dialog = RibbonCustomization {
            keyboard_draft: Some(original),
            keyboard_chord: "Ctrl+U".into(),
            keyboard_alias: "different".into(),
            ..Default::default()
        };
        dialog.stage_binding("view.pan").unwrap();
        let keymap = dialog.keyboard_draft.unwrap();
        assert_eq!(keymap.command_of_alias("different"), Some("View.Pan"));
        assert_eq!(keymap.command_of_alias("move"), None);
    }
    #[test]
    fn concurrent_keymap_change_refuses_to_submit_stale_draft() {
        let original = oblikovati_command_core::Keymap::desktop_defaults().unwrap();
        let mut state = crate::GuiCommandState {
            keymap: Some(original.clone().into()),
            ..Default::default()
        };
        let mut dialog = RibbonCustomization::default();
        dialog.open.set_open(true);
        dialog.sync_keyboard(&state);
        dialog.keyboard_chord = "Ctrl+U".into();
        dialog.stage_binding("edit.undo").unwrap();
        let mut external = original;
        external.set_chord("edit.redo", "Ctrl+R").unwrap();
        state.keymap = Some(external.into());
        dialog.sync_keyboard(&state);
        assert!(dialog.keyboard_conflict);
        let mut actions = Vec::new();
        assert!(!dialog.submit_keyboard(&mut actions));
        assert!(actions.is_empty());
    }
}
