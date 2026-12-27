// SPDX-License-Identifier: GPL-2.0-only
//! Session-local applied commands and a separate editable draft per ribbon tab.
use super::Category;
pub(super) use super::catalog_bridge::{all_commands, from_xml_id};
pub(super) use super::command::Command;
use crate::ribbon::RibbonTab;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    pub command: Command,
    pub large: bool,
    pub text: bool,
    pub expanded: bool,
}
#[derive(Clone, Copy, Default)]
enum SourceSelection {
    #[default]
    Ordinary,
    Range(usize),
    Visible,
}

#[derive(Default)]
pub(super) struct Draft {
    applied: BTreeMap<RibbonTab, Vec<Entry>>,
    staged: BTreeMap<RibbonTab, Vec<Entry>>,
    removed: BTreeMap<RibbonTab, Vec<Entry>>,
    changed_tabs: BTreeSet<RibbonTab>,
    // Keep the panel's group title in place until the editor closes.
    pub(super) retained_panels: BTreeSet<RibbonTab>,
    pub target: RibbonTab,
    pub source: Option<Command>,
    pub source_extra: Vec<Command>,
    source_selection: SourceSelection,
    pub selected: Option<usize>,
    pub target_extra: BTreeSet<usize>,
    target_extent: Option<usize>,
    pub category: Category,
    pub source_descending: bool,
}
impl Draft {
    /// Replaces the applied ribbon customization settings and resets the active draft to match.
    pub fn load_applied(&mut self, settings: BTreeMap<RibbonTab, Vec<Entry>>) {
        self.applied = settings;
        self.open(self.target);
    }
    /// Opens a fresh editing session targeting the given ribbon tab from the applied settings.
    pub fn open(&mut self, target: RibbonTab) {
        self.staged = self.applied.clone();
        self.removed.clear();
        self.changed_tabs.clear();
        self.retained_panels.clear();
        self.target = target;
        self.source = None;
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        self.selected = None;
        self.target_extra.clear();
        self.target_extent = None;
        self.category = Category::All;
        self.source_descending = false;
    }
    /// Returns the staged customization rows for the currently targeted ribbon tab.
    pub fn rows(&self) -> &[Entry] {
        self.staged.get(&self.target).map_or(&[], Vec::as_slice)
    }
    /// Returns the currently applied customization rows for the given ribbon tab.
    pub fn applied(&self, tab: RibbonTab) -> &[Entry] {
        self.applied.get(&tab).map_or(&[], Vec::as_slice)
    }
    #[cfg(test)]
    pub(super) fn applied_mut(&mut self, tab: RibbonTab, entries: Vec<Entry>) {
        self.applied.insert(tab, entries);
    }
    /// Returns the full staged customization map across all ribbon tabs.
    pub fn snapshot(&self) -> &BTreeMap<RibbonTab, Vec<Entry>> {
        &self.staged
    }
    /// Returns the full applied customization map across all ribbon tabs.
    pub fn applied_snapshot(&self) -> &BTreeMap<RibbonTab, Vec<Entry>> {
        &self.applied
    }
    /// Updates the expanded placement flag for a command across applied, staged, and removed entries.
    pub fn relocate(&mut self, tab: RibbonTab, command: Command, expanded: bool) {
        for lists in [&mut self.applied, &mut self.staged, &mut self.removed] {
            if let Some(entries) = lists.get_mut(&tab) {
                for entry in entries.iter_mut().filter(|entry| entry.command == command) {
                    entry.expanded = expanded;
                }
            }
        }
    }
    /// Replaces the staged customization entries with an imported map and marks affected tabs changed.
    pub fn import(&mut self, staged: BTreeMap<RibbonTab, Vec<Entry>>) {
        self.changed_tabs.extend(self.staged.keys().copied());
        self.changed_tabs.extend(staged.keys().copied());
        self.changed_tabs.extend(self.applied.keys().copied());
        self.changed_tabs.insert(self.target);
        self.staged = staged;
        self.removed.clear();
        self.selected = None;
        self.target_extra.clear();
        self.target_extent = None;
        self.source = None;
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        self.normalize();
    }
    /// Returns whether any ribbon tab has unapplied customization changes.
    pub fn changed(&self) -> bool {
        !self.changed_tabs.is_empty()
    }
    /// Returns whether the currently targeted ribbon tab has unapplied customization changes.
    pub fn target_changed(&self) -> bool {
        self.changed_tabs.contains(&self.target)
    }
    /// Switches the active customization target tab and reconciles source and target selections.
    pub fn switch(&mut self, target: RibbonTab) {
        self.target = target;
        self.selected = None;
        self.target_extra.clear();
        self.target_extent = None;
        let mut additional = std::mem::take(&mut self.source_extra);
        additional.retain(|command| self.available(*command));
        self.source = self.source.filter(|command| self.available(*command));
        if self.source.is_none() && !additional.is_empty() {
            self.source = Some(additional.remove(0));
        }
        self.source_extra = additional;
        self.source_selection = SourceSelection::Ordinary;
    }
    /// Returns whether a command is eligible to be added to the active target tab under the current category.
    pub fn available(&self, command: Command) -> bool {
        (command == Command::Separator || !self.rows().iter().any(|row| row.command == command))
            && self.category.contains(command)
    }
    /// Changes the active command category filter and adjusts the source selection accordingly.
    pub fn set_category(&mut self, category: Category) {
        self.category = category;
        self.source = self.source.map(|command| {
            if self.available(command) {
                command
            } else {
                Command::Separator
            }
        });
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
    }
    /// Returns the sorted list of commands currently available to add to the target tab.
    pub fn available_commands(&self) -> Vec<Command> {
        let mut commands: Vec<_> = all_commands()
            .into_iter()
            .filter(|command| self.available(*command))
            .collect();
        commands.sort_by(|left, right| {
            match (*left == Command::Separator, *right == Command::Separator) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ if self.source_descending => sort_name(*right).cmp(&sort_name(*left)),
                _ => sort_name(*left).cmp(&sort_name(*right)),
            }
        });
        commands
    }
    /// Toggles the sort direction of the available commands list.
    pub fn reverse_source_order(&mut self) {
        self.source_descending = !self.source_descending;
        if let SourceSelection::Range(_) = self.source_selection {
            self.source_selection = SourceSelection::Ordinary;
        }
    }
    /// Transfers the selected source commands into the staged target tab entries.
    pub fn add(&mut self) {
        let Some(command) = self.source.filter(|c| self.available(*c)) else {
            return;
        };
        let available = self.available_commands();
        let commands = self.selected_source_commands(command, &available);
        let index = self.insert_target_commands(&commands);
        self.selected = Some(index);
        self.target_extra = (index + 1..index + commands.len()).collect();
        self.target_extent = Some(index + commands.len() - 1);
        self.mark_changed();
        self.advance_source_after_add(command, commands.len(), available);
    }

    fn selected_source_commands(&self, command: Command, available: &[Command]) -> Vec<Command> {
        let mut commands: Vec<_> = available
            .iter()
            .copied()
            .filter(|c| *c == command || self.source_extra.contains(c))
            .collect();
        if let SourceSelection::Visible = self.source_selection
            && let Some(anchor) = commands.iter().position(|c| *c == command)
        {
            commands[..=anchor].rotate_right(1);
        }
        commands
    }

    fn insert_target_commands(&mut self, commands: &[Command]) -> usize {
        let len = self.rows().len();
        let index = self.selected.map_or(len, |i| (i + 1).min(len));
        let entries: Vec<_> = commands
            .iter()
            .map(|c| self.restore_or_default(*c))
            .collect();
        let rows = self.staged.entry(self.target).or_default();
        for (offset, entry) in entries.into_iter().enumerate() {
            rows.insert(index + offset, entry);
        }
        index
    }

    fn advance_source_after_add(
        &mut self,
        command: Command,
        count: usize,
        available: Vec<Command>,
    ) {
        let successor = (count == 1)
            .then(|| {
                available
                    .into_iter()
                    .skip_while(|item| *item != command)
                    .nth(1)
            })
            .flatten();
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        if command != Command::Separator {
            self.source = successor;
        }
    }

    /// Removes the selected entries from the staged target tab and records them for potential restoration.
    pub fn remove(&mut self) {
        let Some(index) = self.selected.filter(|index| *index < self.rows().len()) else {
            return;
        };
        let Some((removed, next)) = self.remove_selected_rows(index) else {
            return;
        };
        self.selected = next;
        self.target_extra.clear();
        self.target_extent = None;
        let first = removed.first().map(|entry| entry.command);
        self.removed.entry(self.target).or_default().extend(removed);
        self.source = first.filter(|command| self.available(*command));
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
        self.mark_changed();
        self.normalize();
    }

    fn remove_selected_rows(&mut self, index: usize) -> Option<(Vec<Entry>, Option<usize>)> {
        let rows = self.staged.get_mut(&self.target)?;
        let mut indices = self.target_extra.clone();
        indices.insert(index);
        let mut removed = Vec::new();
        for &selected in indices.iter().rev() {
            if selected < rows.len() {
                removed.push(rows.remove(selected));
            }
        }
        removed.reverse();
        let next = index - indices.range(..index).count();
        let selected = (!rows.is_empty()).then_some(next.min(rows.len().saturating_sub(1)));
        Some((removed, selected))
    }

    /// Moves a single selected target entry up or down by `delta` positions.
    pub fn move_selected(&mut self, delta: isize) {
        if !self.target_extra.is_empty() {
            return;
        }
        let len = self.rows().len();
        let Some(index) = self.selected else { return };
        let Some(next) = index.checked_add_signed(delta).filter(|n| *n < len) else {
            return;
        };
        let Some(rows) = self.staged.get_mut(&self.target) else {
            return;
        };
        rows.swap(index, next);
        self.selected = Some(next);
        self.target_extent = None;
        self.mark_changed();
    }
    /// Updates the large-icon and text-visibility flags on a staged target entry.
    pub fn set_options(&mut self, index: usize, large: bool, text: bool) {
        let Some(entry) = self
            .staged
            .get_mut(&self.target)
            .and_then(|rows| rows.get_mut(index))
        else {
            return;
        };
        if entry.large != large || entry.text != text {
            entry.large = large;
            entry.text = text;
            self.mark_changed();
        }
    }
    /// Commits all staged customization changes to the applied state.
    pub fn apply(&mut self) {
        self.normalize();
        self.retained_panels
            .extend(self.applied.iter().filter_map(|(tab, entries)| {
                entries
                    .iter()
                    .any(|entry| entry.command != Command::Separator)
                    .then_some(*tab)
            }));
        self.applied = self.staged.clone();
        self.changed_tabs.clear();
        self.removed.clear();
    }
    /// Marks the currently targeted ribbon tab as having unapplied changes.
    pub fn mark_changed(&mut self) {
        self.changed_tabs.insert(self.target);
    }
    /// Sets a single source command selection and clears any multi-select state.
    pub fn reset_source_selection(&mut self, command: Command) {
        self.source = Some(command);
        self.source_extra.clear();
        self.source_selection = SourceSelection::Ordinary;
    }
    /// Sets a single target row selection and clears any multi-select state.
    pub fn reset_target_selection(&mut self, index: usize) {
        self.selected = Some(index);
        self.target_extra.clear();
        self.target_extent = None;
    }
    /// Selects all visible source commands while preserving the current anchor if visible.
    pub fn select_visible_source(&mut self, visible: &[Command]) {
        let Some(first) = visible.first().copied() else {
            return;
        };
        let anchor = self
            .source
            .filter(|command| visible.contains(command))
            .unwrap_or(first);
        self.source = Some(anchor);
        self.source_extra = visible
            .iter()
            .copied()
            .filter(|command| *command != anchor)
            .collect();
        self.source_selection = SourceSelection::Visible;
    }
    /// Selects every staged row in the active target tab.
    pub fn select_all_target(&mut self) {
        let count = self.rows().len();
        if count == 0 {
            return;
        }
        let anchor = self.selected.filter(|index| *index < count).unwrap_or(0);
        self.selected = Some(anchor);
        self.target_extra = (0..count).filter(|index| *index != anchor).collect();
        self.target_extent = None;
    }
    /// Extends the source command range selection by `direction` steps.
    pub fn extend_source(&mut self, direction: isize) {
        let Some(anchor) = self.source else { return };
        let available = self.available_commands();
        let Some(index) = available.iter().position(|c| *c == anchor) else {
            return;
        };
        let extent = match self.source_selection {
            SourceSelection::Range(extent) => extent,
            _ => index,
        };
        let Some(next) = extent
            .checked_add_signed(direction)
            .filter(|n| *n < available.len())
        else {
            return;
        };
        self.source_selection = SourceSelection::Range(next);
        self.source_extra = range_excluding(&available, index, next);
    }
    /// Extends the target row range selection by `direction` steps.
    pub fn extend_target(&mut self, direction: isize) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(next) = self
            .target_extent
            .unwrap_or(index)
            .checked_add_signed(direction)
            .filter(|next| *next < self.rows().len())
        else {
            return;
        };
        self.target_extent = Some(next);
        self.target_extra = (index.min(next)..=index.max(next))
            .filter(|item| *item != index)
            .collect();
    }
    fn normalize(&mut self) {
        self.staged.retain(|_, entries| !entries.is_empty());
    }
    fn restore_or_default(&mut self, command: Command) -> Entry {
        if let Some(entries) = self.removed.get_mut(&self.target)
            && let Some(index) = entries.iter().position(|entry| entry.command == command)
        {
            return entries.remove(index);
        }
        Entry {
            command,
            large: false,
            text: false,
            expanded: false,
        }
    }
}

fn range_excluding(available: &[Command], index: usize, next: usize) -> Vec<Command> {
    (index.min(next)..=index.max(next))
        .filter(|&i| i != index)
        .map(|i| available[i])
        .collect()
}

fn sort_name(command: Command) -> String {
    command
        .label()
        .chars()
        .filter(|character| character.is_alphanumeric() || *character == ' ')
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
