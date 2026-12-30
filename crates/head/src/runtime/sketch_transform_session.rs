// SPDX-License-Identifier: GPL-2.0-only
//! What Copy and Rotate need around their steps (#4430): the settings for the next use, the
//! selection of the sources, the place of the triad, Precise Input, and the clipboard.

use super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{GuiAccessibleRole, GuiShellAction};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

const COPY: &str = "Sketch.Copy";
const ROTATE: &str = "Sketch.Rotate";
pub(super) const PASTE: &str = "Sketch.Paste";
const PRECISE: &str = "precise";
const CLIPBOARD: &str = "clipboard";
const BASE_POINT: &str = "base_point";
const PRECISE_WINDOW: &str = "Precise Input";
/// The settings that the next use of a command has. The clipboard is only for one use.
const SETTINGS: [&str; 5] = ["copy", "optimize", PRECISE, "dimensions", "relations"];
/// The next copy has the same sources and the same base point.
const NEXT_COPY: [&str; 4] = ["entities", "points", BASE_POINT, CLIPBOARD];

type FieldValues = Vec<(String, PanelValue)>;

/// The state of Copy or Rotate that is not in the tool.
#[derive(Default)]
pub(super) struct TransformSession {
    settings: BTreeMap<String, FieldValues>,
    /// The sources that are the selection now.
    sources: Vec<u64>,
    /// The number of the points and the end of the selection: the triad moves when this changes.
    step: Option<(usize, bool)>,
    asked_for_precise: bool,
    precise_shown: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The values of Copy or of Rotate, when one of them is active.
    fn transform_values(&self) -> Option<BTreeMap<String, PanelValue>> {
        let tool = self.workspace.repl().active_tool()?;
        let is_transform = matches!(tool.command_id(), COPY | ROTATE);
        is_transform.then(|| tool.commit_values())
    }

    /// The values that the tool has after a commit. `None` for the other tools.
    pub(super) fn kept_transform_values(&self) -> Option<FieldValues> {
        let copies = self.active_sketch_tool().as_deref() == Some(COPY);
        let is_kept = |id: &str| SETTINGS.contains(&id) || (copies && NEXT_COPY.contains(&id));
        let values = self.transform_values()?.into_iter();
        Some(values.filter(|(id, _)| is_kept(id)).collect())
    }

    /// Give the tool the settings of its last use.
    pub(super) fn restore_transform_settings(&mut self, command: &str) {
        let kept = self.frame.transform.settings.get(command).cloned();
        for (field, value) in kept.unwrap_or_default() {
            self.workspace.edit_active_tool_field(&field, value);
        }
    }

    /// Follow each step of Copy and Rotate, and also their end.
    pub(super) fn follow_transform_tool(&mut self) {
        let Some(values) = self.transform_values() else {
            self.end_transform_session();
            return;
        };
        self.keep_transform_settings();
        self.show_transform_sources();
        self.follow_transform_step(&values);
        let precise = is_on(&values, PRECISE);
        let session = &mut self.frame.transform;
        let asked = std::mem::replace(&mut session.asked_for_precise, precise);
        if precise && !asked && !session.precise_shown {
            self.shell.request_action(GuiShellAction::OpenPreciseInput);
        }
    }

    fn end_transform_session(&mut self) {
        let session = &mut self.frame.transform;
        session.step = None;
        session.asked_for_precise = false;
        session.precise_shown = false;
        if !std::mem::take(&mut session.sources).is_empty() {
            self.workspace.clear_selection();
        }
    }

    fn keep_transform_settings(&mut self) {
        let values = self.kept_transform_values().unwrap_or_default();
        let settings = values.into_iter();
        let settings = settings.filter(|(id, _)| SETTINGS.contains(&id.as_str()));
        if let Some(command) = self.active_sketch_tool() {
            let kept = &mut self.frame.transform.settings;
            kept.insert(command, settings.collect());
        }
    }

    /// The user sees the sources in the color of the selection.
    fn show_transform_sources(&mut self) {
        let picks = self.sketch_picks("entities").into_iter();
        let entity = |pick: String| pick.split('@').next()?.parse().ok();
        let sources: Vec<u64> = picks.filter_map(entity).collect();
        if sources == self.frame.transform.sources {
            return;
        }
        self.workspace.clear_selection();
        for source in &sources {
            self.workspace.select_sketch_entity(*source, true);
        }
        self.frame.transform.sources = sources;
    }

    /// The triad is at the sources, and then at the base point. It stays where the user puts it
    /// until the next step.
    fn follow_transform_step(&mut self, values: &BTreeMap<String, PanelValue>) {
        let places = self.workspace.sketch_tool_places();
        let step = (places.len(), is_on(values, BASE_POINT));
        if self.frame.transform.step.replace(step) == Some(step) {
            return;
        }
        let sources = self.frame.transform.sources.clone();
        let middle = || self.workspace.middle_of_sketch_entities(&sources);
        let place = match places.first() {
            Some(base) => Some(*base),
            None => middle().filter(|_| step.1),
        };
        if let Some(place) = place {
            self.set_triad_place(place);
        }
        if let Some(base) = places.first().filter(|_| is_on(values, CLIPBOARD)) {
            self.fill_clipboard(&sources, *base);
        }
    }

    fn fill_clipboard(&mut self, sources: &[u64], base: [f64; 2]) {
        if let Err(cause) = self.workspace.copy_sketch_geometry(sources, base) {
            self.status_message = cause.to_string();
        }
    }

    /// A switch, a policy, or the button of Copy and Rotate. False for the other tools.
    pub(super) fn switch_transform_option(&mut self, field: &str, value: &PanelValue) -> bool {
        let is_option = matches!(value, PanelValue::Toggle(_));
        if !is_option || self.transform_values().is_none() {
            return false;
        }
        let answer = self.workspace.edit_active_tool_field(field, value.clone());
        self.show_sketch_tool_panel();
        if !answer.error.is_empty() {
            self.status_message = answer.error;
        }
        true
    }

    /// The switch shows whether the Precise Input window is open, because the user can also close
    /// the window itself or open it from the ribbon.
    pub(super) fn follow_precise_window(&mut self) {
        // Escape and Done end the tool without a step.
        if self.transform_values().is_none() {
            self.end_transform_session();
            return;
        }
        let mut widgets = self.frame.accessible_widgets.iter();
        let shown =
            widgets.any(|it| it.role == GuiAccessibleRole::Dialog && it.label == PRECISE_WINDOW);
        if std::mem::replace(&mut self.frame.transform.precise_shown, shown) == shown {
            return;
        }
        self.switch_transform_option(PRECISE, &PanelValue::Toggle(shown));
    }

    /// Paste the copied geometry at the pointer.
    pub(super) fn paste_sketch_geometry(&mut self) -> Result<(), String> {
        let cursor = self.cursor_over_model();
        let cursor = cursor.ok_or("Paste: expected the pointer over the sketch")?;
        let (place, _) = self.sketch_position(cursor)?;
        let pasted = self.workspace.paste_sketch_geometry(place);
        let count = pasted.map_err(|cause| cause.to_string())?.len();
        self.sync_display_from_workspace()?;
        self.status_message = format!("Pasted {count} sketch entities");
        Ok(())
    }

    /// Start the tool again with these values.
    pub(super) fn start_tool_with(
        &mut self,
        command: &str,
        values: FieldValues,
    ) -> Result<(), String> {
        let started = self
            .workspace
            .start_command_in_repl(command, ToolLaunchMode::Create);
        started.map_err(|cause| cause.to_string())?;
        for (field, value) in values {
            self.workspace.edit_active_tool_field(&field, value);
        }
        Ok(())
    }
}

fn is_on(values: &BTreeMap<String, PanelValue>, id: &str) -> bool {
    matches!(values.get(id), Some(PanelValue::Text(state)) if state == "on")
}
