// SPDX-License-Identifier: GPL-2.0-only
//! Windows that show values of the session or of the picked objects, and store the changed ones
//! with Apply or OK: General Preferences, Selection Options, the Information Window, and the Error
//! Log (#4405).

mod error_log;
mod general;
mod information;
mod selection;

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{
    PanelControlSpec as Control, PanelSection, PanelValue, PropertyPanelSpec,
};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

/// The fields that the user changed in the open window, and that are not stored.
pub(super) type Changes = BTreeMap<String, PanelValue>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Window {
    ErrorLog,
    General,
    Information,
    Selection,
}

impl Window {
    const ALL: [Self; 4] = [
        Self::ErrorLog,
        Self::General,
        Self::Information,
        Self::Selection,
    ];

    const fn command(self) -> &'static str {
        match self {
            Self::ErrorLog => error_log::COMMAND,
            Self::General => general::COMMAND,
            Self::Information => information::COMMAND,
            Self::Selection => selection::COMMAND,
        }
    }

    fn of(command: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.command() == command)
    }
}

/// The changed fields of the open window.
#[derive(Debug, Default)]
pub(in crate::runtime) struct SettingsWindow {
    changes: Changes,
    selection: selection::SelectionOptions,
}

fn section(title: &str, controls: Vec<Control>) -> PanelSection {
    PanelSection {
        id: title.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn text_field(label: &str, value: &str) -> Control {
    Control::TextInput {
        id: label.into(),
        label: label.into(),
        value: value.into(),
        required: false,
    }
}

/// Show the changed value in the control that it belongs to.
fn show_change(control: &mut Control, changes: &Changes) {
    match (changes.get(control.id()), control) {
        (Some(PanelValue::Toggle(on)), Control::Toggle { checked, .. }) => *checked = *on,
        (Some(PanelValue::Text(text)), Control::TextInput { value, .. }) => value.clone_from(text),
        (Some(PanelValue::Expression(text)), Control::QuantityInput { expression, .. }) => {
            expression.clone_from(text);
        }
        (Some(PanelValue::Choice(name)), Control::EnumChoice { selected, .. }) => {
            selected.clone_from(name);
        }
        _ => {}
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the window; `false` when `command` is another command.
    pub(in crate::runtime) fn try_settings_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let Some(window) = Window::of(command) else {
            return Ok(false);
        };
        let changes = Changes::new();
        let panel = self.settings_panel(window, &changes)?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.settings.changes = changes;
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    fn settings_panel(
        &mut self,
        window: Window,
        changes: &Changes,
    ) -> Result<PropertyPanelSpec, String> {
        let mut panel = match window {
            Window::ErrorLog => self.error_log_panel(changes)?,
            Window::General => self.general_preferences_panel(),
            Window::Information => self.information_panel()?,
            Window::Selection => self.selection_options_panel(),
        };
        let controls = panel.sections.iter_mut().flat_map(|it| &mut it.controls);
        controls.for_each(|control| show_change(control, changes));
        Ok(panel)
    }

    fn open_settings_window(&self) -> Option<Window> {
        let spec = self.shell.property_panel().active_spec();
        spec.and_then(|spec| Window::of(&spec.command_id))
    }

    pub(in crate::runtime) fn settings_window_is_open(&self) -> bool {
        self.open_settings_window().is_some()
    }

    /// Give an edit to the window; `false` when another panel is open.
    pub(in crate::runtime) fn edit_settings_window(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let Some(window) = self.open_settings_window() else {
            return false;
        };
        let done = match window == Window::ErrorLog && field == error_log::CLEAR {
            true => self.clear_error_log(),
            false => {
                let changes = &mut self.frame.settings.changes;
                changes.insert(field.to_owned(), value.clone());
                Ok(())
            }
        };
        self.show_settings_window(window, done);
        true
    }

    /// Apply or OK; `false` when another panel is open. A refused value keeps the window open.
    pub(in crate::runtime) fn commit_settings_window(&mut self, keep_open: bool) -> bool {
        let Some(window) = self.open_settings_window() else {
            return false;
        };
        let done = self.store_settings(window);
        if done.is_ok() && !keep_open {
            self.shell.close_property_panel();
            return true;
        }
        if done.is_ok() && window != Window::ErrorLog {
            self.frame.settings.changes.clear();
        }
        self.show_settings_window(window, done);
        true
    }

    fn store_settings(&mut self, window: Window) -> Result<(), String> {
        let changes = self.frame.settings.changes.clone();
        match window {
            Window::ErrorLog => {}
            Window::General => self.store_general_preferences(&changes)?,
            Window::Information => self.store_information(&changes)?,
            Window::Selection => self.store_selection_options(&changes),
        }
        Ok(())
    }

    fn show_settings_window(&mut self, window: Window, done: Result<(), String>) {
        let changes = self.frame.settings.changes.clone();
        let panel = self.settings_panel(window, &changes);
        let shown = panel.map(|panel| self.shell.update_property_panel(panel));
        if let Err(cause) = done.and(shown) {
            let diagnostic = Diagnostic::new(Severity::Error, window.command(), &cause);
            self.shell.property_panel_mut().push_diagnostic(diagnostic);
            self.status_message = cause;
        }
    }
}

#[cfg(test)]
#[path = "settings_windows_tests.rs"]
mod tests;
