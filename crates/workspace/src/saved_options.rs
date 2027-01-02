// SPDX-License-Identifier: GPL-2.0-only
//! The options of the person: one record that stays after a restart (#4394).

use crate::{
    ViewLooks, Workspace,
    host::{check_display_values, check_save_values},
    shell_state::ShellHostState,
    wire_extensions::DialogMemory,
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::{
    DisplayModeOptionsView, DisplayOptionsView, GeneralOptionsView, KeymapExport, MarkingMenuView,
    PartOptionsView, SaveOptionsView,
};
use oblikovati_command_core::{MarkingMenuDisplay, MarkingMenus, SketchApplicationOptions};
use oblikovati_foundation::UiScaleOptions;
use oblikovati_storage::DocumentFiles;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// A group that is not in the file keeps its default.
#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SavedOptions {
    general: Option<GeneralOptionsView>,
    display: Option<DisplayOptionsView>,
    new_windows: Option<DisplayModeOptionsView>,
    sketch: Option<SketchApplicationOptions>,
    part: Option<PartOptionsView>,
    save: Option<SaveOptionsView>,
    keymap: Option<KeymapExport>,
    keymap_default_aliases: Option<bool>,
    marking_menus: Option<Vec<MarkingMenuView>>,
    marking_menu_display: Option<MarkingMenuDisplay>,
    /// The text factor, when the person chose one, and the icon factor.
    ui_scale: Option<(Option<f32>, f32)>,
    dialogs: Option<DialogMemory>,
    undo_depth: Option<usize>,
    view_looks: Option<ViewLooks>,
}

impl SavedOptions {
    fn of(state: &WorkspaceState) -> Self {
        let (shell, preferences) = (&state.shell, state.preferences());
        let scale = preferences.ui_scale;
        Self {
            general: Some(shell.general_options.clone()),
            display: Some(state.display_options()),
            new_windows: Some(shell.display_mode_options.clone()),
            sketch: Some(shell.sketch_options.clone()),
            part: Some(shell.part_options.clone()),
            save: Some(shell.save_options.clone()),
            keymap: Some(preferences.keymap.export()),
            keymap_default_aliases: Some(preferences.keymap.default_aliases()),
            marking_menus: Some(preferences.marking_menus.all()),
            marking_menu_display: Some(preferences.marking_menu_display),
            ui_scale: Some((scale.saved_font(), scale.icon())),
            dialogs: Some(state.wire_extensions.panels.memory.clone()),
            undo_depth: Some(preferences.options.undo_depth),
            view_looks: Some(preferences.view_looks),
        }
    }

    /// Check all groups before the first one changes.
    fn check(&self) -> Result<(), String> {
        if let Some(sketch) = &self.sketch {
            sketch.validate()?;
        }
        if let Some(menus) = &self.marking_menus {
            let mut validated = MarkingMenus::default();
            for menu in menus {
                validated.set(menu.clone())?;
            }
        }
        self.view_looks.as_ref().map_or(Ok(()), ViewLooks::check)?;
        let display = self.display.as_ref().map_or(Ok(()), check_display_values);
        let save = || self.save.as_ref().map_or(Ok(()), check_save_values);
        display.and_then(|()| save()).map_err(|cause| cause.0)
    }

    fn restore(mut self, state: &mut WorkspaceState) -> Result<(), String> {
        self.check()?;
        self.restore_preferences(state)?;
        put(
            &mut state.wire_extensions.panels.memory,
            self.dialogs.take(),
        );
        let display = self.display.take();
        self.restore_groups(&mut state.shell);
        let Some(display) = display else {
            return Ok(());
        };
        let theme = display.color_scheme.clone();
        state.shell.display_options = display;
        // The theme is last: a theme of an earlier session can be gone.
        state.preferences_mut().themes.select(&theme).map(|_| ())
    }

    fn restore_preferences(&mut self, state: &mut WorkspaceState) -> Result<(), String> {
        self.restore_keymap(state)?;
        if let Some(depth) = self.undo_depth {
            state.set_undo_depth(depth)?;
        }
        self.restore_marking_menus(state)?;
        if let Some(factors) = self.ui_scale {
            state.preferences_mut().ui_scale = ui_scale_of(factors)?;
        }
        put(
            &mut state.preferences_mut().view_looks,
            self.view_looks.take(),
        );
        Ok(())
    }

    fn restore_marking_menus(&mut self, state: &mut WorkspaceState) -> Result<(), String> {
        if let Some(menus) = self.marking_menus.take() {
            let mut restored = MarkingMenus::default();
            for menu in menus {
                restored.set(menu)?;
            }
            state.preferences_mut().marking_menus = Arc::new(restored);
        }
        let preferences = state.preferences_mut();
        put(
            &mut preferences.marking_menu_display,
            self.marking_menu_display.take(),
        );
        Ok(())
    }

    fn restore_keymap(&self, state: &mut WorkspaceState) -> Result<(), String> {
        if self.keymap.is_none() && self.keymap_default_aliases.is_none() {
            return Ok(());
        }
        state.change_keymap(|keymap| {
            if let Some(saved) = &self.keymap {
                keymap.restore_saved(saved)?;
            }
            if let Some(enabled) = self.keymap_default_aliases {
                keymap.enable_default_aliases(enabled);
            }
            Ok(())
        })
    }

    fn restore_groups(self, shell: &mut ShellHostState) {
        put(&mut shell.general_options, self.general);
        put(&mut shell.display_mode_options, self.new_windows);
        put(&mut shell.sketch_options, self.sketch);
        put(&mut shell.part_options, self.part);
        // Options files of 0.171 and before hold `false`, which no chamfer obeyed (#4394).
        shell.part_options.chamfer_flat_corners = true;
        put(&mut shell.save_options, self.save);
    }
}

/// A file without a text factor lets the text follow the icons.
fn ui_scale_of((font, icon): (Option<f32>, f32)) -> Result<UiScaleOptions, String> {
    let scale = UiScaleOptions::from_stored(font.unwrap_or(icon), icon)?;
    Ok(match font {
        Some(_) => scale,
        None => scale.with_automatic_font(),
    })
}

fn put<T>(place: &mut T, saved: Option<T>) {
    if let Some(saved) = saved {
        *place = saved;
    }
}

impl WorkspaceState {
    /// The display options, with the theme that is active now.
    pub(crate) fn display_options(&self) -> DisplayOptionsView {
        DisplayOptionsView {
            color_scheme: self.preferences().themes.active().name().into(),
            ..self.shell.display_options.clone()
        }
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// All options of the person in one record for the options file.
    ///
    /// # Errors
    /// Returns the cause when an option has no JSON form.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.saved_options().unwrap()["save"].is_object());
    /// ```
    pub fn saved_options(&self) -> Result<Value, String> {
        serde_json::to_value(SavedOptions::of(&self.state)).map_err(|cause| cause.to_string())
    }

    /// Use the options of an earlier session.
    ///
    /// # Errors
    /// Returns the group or the value that is not correct; the options then keep their values. An
    /// unknown theme keeps the theme in use, and the other options are in effect.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let saved = ws.saved_options().unwrap();
    /// ws.restore_options(saved).unwrap();
    /// ```
    pub fn restore_options(&mut self, saved: Value) -> Result<(), String> {
        let shape = |cause| format!("application options: expected their stored shape ({cause})");
        let saved: SavedOptions = serde_json::from_value(saved).map_err(shape)?;
        saved.restore(&mut self.state)
    }

    /// The options of the orientation control, and the theme, as `options.getGroup` gives them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.display_options().cube_size_px, 120);
    /// ```
    pub fn display_options(&self) -> DisplayOptionsView {
        self.state.display_options()
    }

    /// Keep the values that the person chose in the window.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let mut options = ws.display_options();
    /// options.view_cube_hidden = true;
    /// ws.keep_display_options(options);
    /// assert!(ws.display_options().view_cube_hidden);
    /// ```
    pub fn keep_display_options(&mut self, options: DisplayOptionsView) {
        self.state.shell.display_options = options;
    }

    /// True when the application starts with a new part, and not with Home.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).starts_with_new_part());
    /// ```
    pub fn starts_with_new_part(&self) -> bool {
        let action = self.state.shell.general_options.startup_action;
        action == oblikovati_api::types::STARTUP_NEW_PART
    }
}
