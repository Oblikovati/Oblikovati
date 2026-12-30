// SPDX-License-Identifier: GPL-2.0-only
//! The Application Options panel, the orientation control, and the options file (#4394).

use super::{
    DesktopRuntime,
    document_settings::unchanged_actions,
    prompt_preferences,
    shell_panel_apply::{spec_choice, spec_toggle},
};
use oblikovati_api::{
    types::{STARTUP_EMPTY_WORKSPACE, STARTUP_NEW_PART},
    wire::*,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{GuiShellAction, ShellPanelKind, read_sketch_options, sketch_options_page};
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

const SECTION: &str = "application_options";
const NEW_PART: &str = "New Part";
const HOME: &str = "Home";

/// What the runtime last saw, thus it writes only a change.
#[derive(Default)]
pub(super) struct SeenOptions {
    /// The display options of the workspace and of the window after the last frame.
    display: Option<[DisplayOptionsView; 2]>,
    saved: Option<serde_json::Value>,
    wire_calls: u64,
    /// The person used a key or a button since the last check.
    touched: bool,
    /// The Application Options below the open Constraint Settings.
    pub(super) below: Option<PropertyPanelSpec>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A wrong section must not stop the application: the defaults stay, and the status line tells
    /// the person why.
    pub(super) fn load_application_options(&mut self, path: &Path) {
        let loaded = prompt_preferences::load_section(path, SECTION)
            .and_then(|saved| saved.map_or(Ok(()), |saved| self.workspace.restore_options(saved)));
        if let Err(cause) = loaded {
            self.status_message = cause;
        }
        self.frame.options.saved = self.workspace.saved_options().ok();
    }

    /// Open a new part when the options ask for it and the start gave no document.
    pub(super) fn run_startup_action(&mut self) -> Result<(), String> {
        let empty = self.workspace.active_document_id().is_none();
        match empty && self.workspace.starts_with_new_part() {
            true => self.run_action(&GuiShellAction::NewPart),
            false => Ok(()),
        }
    }

    pub(super) fn note_option_input(&mut self, events: &[ViewportEvent]) {
        self.frame.options.touched |= events
            .iter()
            .any(|event| !matches!(event, ViewportEvent::Input(ViewportInput::Motion { .. })));
    }

    /// The side that changed since the last frame gives its values to the other side.
    pub(super) fn sync_display_options(&mut self) {
        let wanted = self.workspace.display_options();
        let shown = self.shell.display_options(wanted.clone());
        let seen = self.frame.options.display.as_ref();
        if seen.is_none_or(|[workspace, _]| *workspace != wanted) {
            self.shell.show_display_options(&wanted);
        } else if seen.is_some_and(|[_, window]| *window != shown) {
            self.workspace.keep_display_options(shown);
            self.frame.options.touched = true;
        }
        let wanted = self.workspace.display_options();
        let shown = self.shell.display_options(wanted.clone());
        self.frame.options.display = Some([wanted, shown]);
    }

    /// Write the options after a change; without an options file they stay for this session.
    pub(super) fn save_changed_options(&mut self) {
        let calls = self.frame.wire_calls;
        let touched = std::mem::take(&mut self.frame.options.touched);
        if !touched && self.frame.options.wire_calls == calls {
            return;
        }
        self.frame.options.wire_calls = calls;
        if let Err(cause) = self.write_changed_options() {
            self.status_message = cause;
        }
    }

    fn write_changed_options(&mut self) -> Result<(), String> {
        let Some(path) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        let options = self.workspace.saved_options()?;
        if self.frame.options.saved.as_ref() == Some(&options) {
            return Ok(());
        }
        let written = prompt_preferences::save_section(path, SECTION, &options);
        // A folder that refuses the file gives one message for each change, not one for each frame.
        self.frame.options.saved = Some(options);
        written
    }

    /// The Application Options panel with the values that are in effect.
    pub(super) fn fill_application_options_panel(&mut self) {
        let Some(mut spec) = self.shell.property_panel().spec().cloned() else {
            return;
        };
        let startup = if self.workspace.starts_with_new_part() {
            NEW_PART
        } else {
            HOME
        };
        let save = self.save_group().is_ok_and(|save| save.save_dependents);
        let theme = self.theme_choice();
        for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
            update_option_control(control, &theme, startup, save);
        }
        let sketch = sketch_options_page(self.workspace.sketch_options());
        spec.sections.retain(|page| page.id != sketch.id);
        spec.sections.push(sketch);
        spec.actions = unchanged_actions();
        self.shell.update_property_panel(spec);
    }

    /// The names of all themes, and the name of the active one.
    fn theme_choice(&self) -> (Vec<String>, String) {
        let themes = &self.workspace.preferences().themes;
        let names = themes.themes().iter().map(|one| one.name().into());
        (names.collect(), themes.active().name().to_owned())
    }

    pub(super) fn apply_application_options(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        if let Some(theme) = spec_choice(spec, "theme") {
            self.set_active_theme(theme)?;
        }
        if let Some(startup) = spec_choice(spec, "startup_action") {
            self.apply_startup_choice(startup)?;
        }
        if let Some(save_dependents) = spec_toggle(spec, "save_dependents") {
            self.apply_save_dependents(save_dependents)?;
        }
        self.apply_sketch_page(spec)?;
        Ok("Applied Application Options".into())
    }

    /// The panel has no settings of the document; the Constraint Settings have them.
    fn apply_sketch_page(&mut self, spec: Option<&PropertyPanelSpec>) -> Result<(), String> {
        let before = self.workspace.sketch_options().clone();
        let Some(spec) = spec else { return Ok(()) };
        let (options, _) = read_sketch_options(spec, (before.clone(), None))?;
        if options == before {
            return Ok(());
        }
        self.run_action(&GuiShellAction::SetSketchOptions(options))
    }

    /// Open the Constraint Settings above the Application Options, which keep their edits.
    pub(super) fn open_settings_of_options(&mut self) {
        let options = self.shell.property_panel().spec().cloned();
        self.open_shell_panel(ShellPanelKind::ConstraintSettings);
        self.frame.options.below = options;
    }

    /// Show the Application Options again after the panel above them closed.
    pub(super) fn return_to_options(&mut self) {
        if let Some(options) = self.frame.options.below.take() {
            self.open_shell_panel(ShellPanelKind::ApplicationOptions);
            self.shell.update_property_panel(options);
        }
    }

    fn apply_save_dependents(&mut self, save_dependents: bool) -> Result<(), String> {
        let save = SaveOptionsView {
            save_dependents,
            ..self.save_group()?
        };
        self.set_option_group(OptionGroupView {
            group: OPTION_GROUP_SAVE.into(),
            save: Some(Box::new(save)),
            ..Default::default()
        })
    }

    fn apply_startup_choice(&mut self, label: &str) -> Result<(), String> {
        let startup_action = match label {
            NEW_PART => STARTUP_NEW_PART,
            HOME => STARTUP_EMPTY_WORKSPACE,
            other => {
                return Err(format!(
                    "startup action {other:?}: expected {NEW_PART:?} or {HOME:?}"
                ));
            }
        };
        self.set_option_group(OptionGroupView {
            group: OPTION_GROUP_GENERAL.into(),
            general: Some(Box::new(GeneralOptionsView { startup_action })),
            ..Default::default()
        })
    }

    fn set_option_group(&mut self, group: OptionGroupView) -> Result<(), String> {
        self.call_workspace_json(METHOD_OPTIONS_SET_GROUP, &group)
            .map(|_| ())
    }

    fn save_group(&mut self) -> Result<SaveOptionsView, String> {
        let args = GetOptionGroupArgs {
            group: OPTION_GROUP_SAVE.into(),
        };
        let reply = self.call_workspace_json(METHOD_OPTIONS_GET_GROUP, &args)?;
        let group: OptionGroupView = serde_json::from_slice(&reply)
            .map_err(|cause| format!("save options: expected an option group ({cause})"))?;
        group
            .save
            .map(|save| *save)
            .ok_or_else(|| "save options: expected the group, got none".into())
    }
}

fn update_option_control(
    control: &mut PanelControlSpec,
    theme: &(Vec<String>, String),
    startup: &str,
    save: bool,
) {
    match control {
        PanelControlSpec::EnumChoice {
            id,
            selected,
            options,
            ..
        } if id == "theme" => (*options, *selected) = theme.clone(),
        PanelControlSpec::EnumChoice { selected, .. } => *selected = startup.into(),
        PanelControlSpec::Toggle { id, checked, .. } if id == "save_dependents" => *checked = save,
        _ => {}
    }
}
