// SPDX-License-Identifier: GPL-2.0-only
//! Track explicit tool-window visibility independently of whether a parent is drawn.
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DockVisibility {
    #[default]
    Closed,
    Open,
    Suspended,
}

#[derive(Debug, Default)]
struct DockStateValue {
    visibility: Cell<DockVisibility>,
    close_pending: Cell<bool>,
    title: RefCell<Option<std::ffi::CString>>,
}

/// A window owner retains this state even while its UI is suspended.
#[derive(Clone, Debug, Default)]
pub(crate) struct DockableState(Rc<DockStateValue>);
impl DockableState {
    pub(crate) fn is_open(&self) -> bool {
        self.0.visibility.get() == DockVisibility::Open
    }
    pub(crate) fn is_requested(&self) -> bool {
        self.0.visibility.get() != DockVisibility::Closed
    }
    pub(crate) fn set_open(&self, open: bool) {
        self.set_visibility(if open {
            DockVisibility::Open
        } else {
            DockVisibility::Closed
        });
    }
    pub(crate) fn set_title(&self, title: &str) -> Result<(), String> {
        if self
            .0
            .title
            .borrow()
            .as_ref()
            .is_some_and(|current| current.as_bytes() == title.as_bytes())
        {
            return Ok(());
        }
        *self.0.title.borrow_mut() = Some(validate_title(title)?);
        Ok(())
    }
    pub(crate) fn set_suspended(&self, suspended: bool) {
        match (self.0.visibility.get(), suspended) {
            (DockVisibility::Open, true) => self.set_visibility(DockVisibility::Suspended),
            (DockVisibility::Suspended, false) => self.set_visibility(DockVisibility::Open),
            _ => {}
        }
    }
    pub(crate) fn set_visibility(&self, next: DockVisibility) {
        let previous = self.0.visibility.replace(next);
        if previous == DockVisibility::Open && next != DockVisibility::Open {
            self.0.close_pending.set(true);
        } else if next == DockVisibility::Open {
            self.0.close_pending.set(false);
        }
    }
}

struct DockRegistryEntry {
    title: std::ffi::CString,
    state: Rc<DockStateValue>,
    was_open: bool,
    #[cfg(test)]
    owner_type: &'static str,
}

/// The GUI owner records closed windows after all controls finish drawing.
#[derive(Default)]
pub(crate) struct DockRegistry {
    windows: Vec<DockRegistryEntry>,
    active_history: Vec<u32>,
}
impl DockRegistry {
    pub(crate) fn reconcile_native_tabs(&mut self, ui: &imgui::Ui) -> Result<bool, String> {
        let changed = self.reconcile(|title| crate::widget_abi::close_dock_tab(ui, title))?;
        self.sync_native_selected_tab(ui);
        Ok(changed)
    }

    fn sync_native_selected_tab(&mut self, ui: &imgui::Ui) {
        let mut selected_ids = Vec::new();
        for entry in &self.windows {
            if entry.state.visibility.get() != DockVisibility::Open {
                continue;
            }
            let title = entry.state.title.borrow();
            let current = title.as_ref().unwrap_or(&entry.title);
            if crate::widget_abi::dock_tab_is_selected(ui, current) {
                selected_ids.push(crate::widget_abi::dock_window_identity(current));
            }
        }
        for id in selected_ids {
            self.active_history.retain(|known| *known != id);
            self.active_history.push(id);
        }
    }

    pub(crate) fn register<T: crate::dockable_window::TabbedDockableWindow + 'static>(
        &mut self,
        title: &str,
        state: &DockableState,
    ) -> Result<(), String> {
        let title = validate_title(title)?;
        let state = Rc::clone(&state.0);
        if self.windows.iter().any(|e| Rc::ptr_eq(&e.state, &state)) {
            return Err(format!(
                "dockable window {title:?}: expected one registration per owner"
            ));
        }
        self.windows.push(new_registry_entry(
            title,
            state,
            #[cfg(test)]
            std::any::type_name::<T>(),
        ));
        Ok(())
    }

    pub(crate) fn reconcile(
        &mut self,
        mut closed: impl FnMut(&std::ffi::CStr),
    ) -> Result<bool, String> {
        let active = self.active_identities()?;
        let (mut changed, mut index) = (false, 0);
        self.windows.retain_mut(|entry| {
            let idx = index;
            index += 1;
            let (keep, entry_changed) = reconcile_entry(entry, idx, &active, &mut closed);
            changed |= entry_changed;
            keep
        });
        self.sync_active_history();
        Ok(changed)
    }

    /// Return the currently restored active dock tab title after reconciliation (`D4`).
    #[cfg(test)]
    pub(crate) fn active_tab_title(&self) -> Option<String> {
        let active_id = *self.active_history.last()?;
        self.windows.iter().find_map(|entry| {
            let open = entry.state.visibility.get() == DockVisibility::Open;
            let title = entry.state.title.borrow();
            let current = title.as_ref().unwrap_or(&entry.title);
            (open && crate::widget_abi::dock_window_identity(current) == active_id)
                .then(|| current.to_string_lossy().into_owned())
        })
    }

    #[cfg(test)]
    pub(crate) fn registered_windows(&self) -> Vec<(String, &'static str, DockableState)> {
        self.windows
            .iter()
            .map(|entry| {
                let owner = entry
                    .owner_type
                    .rsplit("::")
                    .next()
                    .unwrap_or(entry.owner_type);
                (
                    entry.title.to_string_lossy().into_owned(),
                    owner,
                    DockableState(Rc::clone(&entry.state)),
                )
            })
            .collect()
    }

    fn sync_active_history(&mut self) {
        let mut open_ids = Vec::new();
        for entry in &self.windows {
            if entry.state.visibility.get() != DockVisibility::Open {
                continue;
            }
            let title = entry.state.title.borrow();
            let current = title.as_ref().unwrap_or(&entry.title);
            open_ids.push(crate::widget_abi::dock_window_identity(current));
        }
        self.active_history.retain(|id| open_ids.contains(id));
        for id in open_ids {
            if !self.active_history.contains(&id) {
                self.active_history.push(id);
            }
        }
    }
    #[cfg(test)]
    pub(crate) fn owner_instance_counts(&self) -> BTreeMap<&'static str, usize> {
        let mut counts = BTreeMap::new();
        for entry in &self.windows {
            let owner = entry
                .owner_type
                .rsplit("::")
                .next()
                .unwrap_or(entry.owner_type);
            *counts.entry(owner).or_insert(0) += 1;
        }
        counts
    }
    #[cfg(test)]
    pub(crate) fn owner_types(&self) -> std::collections::BTreeSet<&'static str> {
        self.windows
            .iter()
            .map(|entry| {
                entry
                    .owner_type
                    .rsplit("::")
                    .next()
                    .unwrap_or(entry.owner_type)
            })
            .collect()
    }
    fn active_identities(&self) -> Result<BTreeMap<u32, usize>, String> {
        let mut active = BTreeMap::new();
        for (index, entry) in self.windows.iter().enumerate() {
            let state = &entry.state;
            if Rc::strong_count(state) == 1 || state.visibility.get() == DockVisibility::Closed {
                continue;
            }
            let title = state.title.borrow();
            let title = title.as_ref().unwrap_or(&entry.title);
            let identity = crate::widget_abi::dock_window_identity(title);
            if let Some(previous) = active.insert(identity, index) {
                return Err(format!(
                    "dockable window title {:?}, identity {identity:#x}: expected unique active owners, found {previous} and {index}",
                    title.to_string_lossy()
                ));
            }
        }
        Ok(active)
    }
}
fn reconcile_entry(
    entry: &mut DockRegistryEntry,
    entry_index: usize,
    active: &BTreeMap<u32, usize>,
    closed: &mut impl FnMut(&std::ffi::CStr),
) -> (bool, bool) {
    let dropped = Rc::strong_count(&entry.state) == 1;
    let state = &entry.state;
    let next_title = state.title.borrow().clone();
    let mut changed = close_if_renamed(entry, next_title.as_deref(), active, closed);
    let final_title = next_title.as_deref().unwrap_or(&entry.title);
    changed |=
        close_if_pending_or_dropped(entry, entry_index, (dropped, final_title), active, closed);
    if let Some(title) = next_title {
        entry.title = title;
    }
    entry.was_open = state.visibility.get() == DockVisibility::Open;
    (!dropped, changed)
}

fn close_if_renamed(
    entry: &DockRegistryEntry,
    next_title: Option<&std::ffi::CStr>,
    active: &BTreeMap<u32, usize>,
    closed: &mut impl FnMut(&std::ffi::CStr),
) -> bool {
    let old_id = crate::widget_abi::dock_window_identity(&entry.title);
    let next_id = next_title.map(crate::widget_abi::dock_window_identity);
    let renamed = entry.was_open && next_id.is_some_and(|id| id != old_id);
    if renamed && !active.contains_key(&old_id) {
        closed(&entry.title);
        return true;
    }
    false
}

fn close_if_pending_or_dropped(
    entry: &DockRegistryEntry,
    entry_index: usize,
    (dropped, final_title): (bool, &std::ffi::CStr),
    active: &BTreeMap<u32, usize>,
    closed: &mut impl FnMut(&std::ffi::CStr),
) -> bool {
    let state = &entry.state;
    let pending = state.close_pending.replace(false);
    let dropped_open =
        dropped && (entry.was_open || state.visibility.get() == DockVisibility::Open);
    let final_id = crate::widget_abi::dock_window_identity(final_title);
    let suspended = state.visibility.get() == DockVisibility::Suspended
        && active.get(&final_id) == Some(&entry_index);
    if (pending || dropped_open) && (!active.contains_key(&final_id) || suspended) {
        closed(final_title);
        return true;
    }
    false
}

fn new_registry_entry(
    title: std::ffi::CString,
    state: Rc<DockStateValue>,
    #[cfg(test)] owner_type: &'static str,
) -> DockRegistryEntry {
    DockRegistryEntry {
        title,
        state,
        was_open: false,
        #[cfg(test)]
        owner_type,
    }
}

fn validate_title(title: &str) -> Result<std::ffi::CString, String> {
    std::ffi::CString::new(title)
        .map_err(|_| format!("dockable window title {title:?}: expected NUL-free text"))
}

#[cfg(test)]
#[path = "dockable_lifecycle/tests.rs"]
mod tests;
