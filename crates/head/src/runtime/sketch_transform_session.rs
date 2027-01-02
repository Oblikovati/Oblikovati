// SPDX-License-Identifier: GPL-2.0-only
//! What Copy, Rotate, Scale, and Stretch need around their steps (#4430): the settings for the next use, the
//! selection of the sources, the place of the triad, Precise Input, and the clipboard.

use super::{DesktopRuntime, edited_sketch::EditedSketch, sketch_transform_pages::QUESTIONS};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{GuiAccessibleRole, GuiShellAction};
use oblikovati_workspace::{DocumentFiles, Workspace};
use std::collections::BTreeMap;

const COPY: &str = "Sketch.Copy";
const ROTATE: &str = "Sketch.Rotate";
const SCALE: &str = "Sketch.Scale";
const STRETCH: &str = "Sketch.Stretch";
pub(super) const PASTE: &str = "Sketch.Paste";
const PRECISE: &str = "precise";
const CLIPBOARD: &str = "clipboard";
const BASE_POINT: &str = "base_point";
const PRECISE_WINDOW: &str = "Precise Input";
/// The field with the base point or the center, and the end point.
const POINTS: &str = "points";
const HELD_STRETCH: &str = "A constraint or a dimension holds the geometry.";
const ANGLE: &str = "primary";
/// The settings that the next use of a command has. The clipboard and the option that makes a copy
/// are only for one use.
const SETTINGS: [&str; 4] = ["optimize", PRECISE, "dimensions", "relations"];
/// The option that leaves the sources; it stays until the panel closes.
const KEEPS_SOURCES: &str = "copy";
/// The next copy has the same sources and the same base point.
const NEXT_COPY: [&str; 4] = ["entities", "points", BASE_POINT, CLIPBOARD];

type FieldValues = Vec<(String, PanelValue)>;

/// What the panel shows in place of its fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TransformPage {
    /// The policy for the dimensions or for the relations is a question. The switches keep the
    /// answers No and Yes.
    Question([&'static str; 2]),
    /// A relation or a dimension that the user keeps stopped the change.
    Refused,
}

/// The state of these tools that is not in the tool itself.
#[derive(Default)]
pub(super) struct TransformSession {
    settings: BTreeMap<String, FieldValues>,
    /// The settings are for one sketch, as Precise Input is.
    settings_of: Option<EditedSketch>,
    pub(super) page: Option<TransformPage>,
    /// The sources that are the selection now.
    sources: Vec<u64>,
    /// The number of the points and the end of the selection: the triad moves when this changes.
    step: Option<(usize, bool)>,
    asked_for_precise: bool,
    precise_shown: bool,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The values of the active tool, when it is one of these tools.
    fn transform_values(&self) -> Option<BTreeMap<String, PanelValue>> {
        let tool = self.workspace.repl().active_tool()?;
        let is_transform = matches!(tool.command_id(), COPY | ROTATE | SCALE | STRETCH);
        is_transform.then(|| tool.commit_values())
    }

    /// The same values in the form in which a tool starts.
    pub(super) fn transform_field_values(&self) -> Option<FieldValues> {
        self.transform_values()
            .map(|values| values.into_iter().collect())
    }

    pub(super) fn transform_is_active(&self) -> bool {
        self.transform_values().is_some()
    }

    /// The next click selects geometry, because the base point or the center comes later.
    pub(super) fn transform_takes_geometry(&self) -> bool {
        let values = self.transform_values();
        values.is_some_and(|values| !is_on(&values, BASE_POINT))
            && self.sketch_picks(POINTS).is_empty()
    }

    /// One of these tools has its base point or its center.
    pub(super) fn transform_has_base(&self) -> bool {
        self.transform_is_active() && !self.sketch_picks(POINTS).is_empty()
    }

    /// The user moved the start of the typed positions, thus the base point of Stretch is no
    /// longer this start, and the tool asks for it again (stretch-53).
    pub(super) fn ask_stretch_base_again(&mut self) {
        let is_stretch = self.active_sketch_tool().as_deref() == Some(STRETCH);
        if !is_stretch || !self.transform_has_base() {
            return;
        }
        let mut values = self.transform_field_values().unwrap_or_default();
        values.retain(|(id, _)| id != POINTS);
        // The step is known, thus the triad stays where the user puts it.
        self.frame.transform.step = Some((0, true));
        self.restart_sketch_tool(STRETCH, Some(values));
    }

    fn precise_switch_is_on(&self) -> bool {
        let values = self.transform_values();
        values.is_some_and(|values| is_on(&values, PRECISE))
    }

    /// Rotate or Scale has its center, and the keys go to its angle or its factor.
    pub(super) fn waits_for_transform_value(&self) -> bool {
        self.takes_transform_value() && !self.sketch_picks(POINTS).is_empty()
    }

    /// The last value of the active tool comes from the keys.
    fn takes_transform_value(&self) -> bool {
        matches!(self.active_sketch_tool().as_deref(), Some(ROTATE | SCALE))
    }

    pub(super) fn is_rotating(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(ROTATE)
    }

    /// The user is still in the Precise Input window after a typed center, thus the value stays
    /// empty until the first key, or until the window closes (rotate-22).
    pub(super) fn hold_transform_value(&mut self) {
        self.replace_waiting_value("0", "");
    }

    /// The user goes from the center to the value, which starts at zero.
    pub(super) fn start_transform_value(&mut self) {
        self.replace_waiting_value("", "0");
    }

    /// Give the angle or the factor the text `new` while it has the text `old`.
    fn replace_waiting_value(&mut self, old: &str, new: &str) {
        let values = self.transform_values().unwrap_or_default();
        let shown = match values.get(ANGLE) {
            Some(PanelValue::Text(text) | PanelValue::Expression(text)) => text.as_str(),
            _ => "",
        };
        if self.waits_for_transform_value() && shown == old {
            let value = PanelValue::Expression(new.into());
            self.workspace.edit_active_tool_field(ANGLE, value);
            self.show_sketch_tool_panel();
        }
    }

    /// The values that the tool has after a commit. `None` for the other tools.
    pub(super) fn kept_transform_values(&self) -> Option<FieldValues> {
        let copies = self.active_sketch_tool().as_deref() == Some(COPY);
        let is_kept = |id: &str| {
            SETTINGS.contains(&id) || id == KEEPS_SOURCES || (copies && NEXT_COPY.contains(&id))
        };
        let values = self.transform_values()?.into_iter();
        Some(values.filter(|(id, _)| is_kept(id)).collect())
    }

    /// Give the tool the settings of its last use.
    pub(super) fn restore_transform_settings(&mut self, command: &str) {
        let session = &mut self.frame.transform;
        if session.settings_of != self.frame.edited_sketch {
            session.settings_of = self.frame.edited_sketch;
            session.settings.clear();
        }
        let Some(kept) = self.frame.transform.settings.get(command).cloned() else {
            return;
        };
        for (field, value) in kept {
            self.workspace.edit_active_tool_field(&field, value);
        }
        self.show_sketch_tool_panel();
    }

    /// Start Stretch again at its end point after a relation or a dimension held the geometry
    /// (stretch-14). False for each other refusal.
    pub(super) fn holds_stretch(&mut self, error: &str, before: Option<FieldValues>) -> bool {
        let Some(values) = before.filter(|_| Workspace::<F>::is_held_stretch(error)) else {
            return false;
        };
        self.restart_sketch_tool(STRETCH, Some(values));
        self.show_sketch_tool_panel();
        self.status_message = format!("{HELD_STRETCH} {}", self.status_message);
        true
    }

    /// Follow each step of these tools, and also their end.
    pub(super) fn follow_transform_tool(&mut self) {
        let Some(values) = self.transform_values() else {
            self.end_transform_session();
            return;
        };
        self.keep_transform_settings();
        self.show_transform_sources();
        self.follow_transform_step(&values);
        let precise = self.wants_precise_window(&values);
        let session = &mut self.frame.transform;
        let asked = std::mem::replace(&mut session.asked_for_precise, precise);
        if precise && !asked && !session.precise_shown {
            self.shell.request_action(GuiShellAction::OpenPreciseInput);
        }
        // The user turned the switch off, thus the window that it opened must not stay (copy-27).
        if !precise && asked && session.precise_shown {
            self.shell.request_action(GuiShellAction::ClosePreciseInput);
        }
    }

    /// Scale and Stretch have their positions after the selection of the geometry, and only then the
    /// window is open (stretch-06, scale-09). The factor of Scale is not a position.
    fn wants_precise_window(&self, values: &BTreeMap<String, PanelValue>) -> bool {
        let takes_position = match self.active_sketch_tool().as_deref() {
            Some(STRETCH) => is_on(values, BASE_POINT),
            Some(SCALE) => is_on(values, BASE_POINT) && !self.waits_for_transform_value(),
            _ => true,
        };
        is_on(values, PRECISE) && takes_position
    }

    fn end_transform_session(&mut self) {
        let session = &mut self.frame.transform;
        if session.step.take().is_some() {
            // The next operation asks again.
            for prompt in QUESTIONS {
                self.frame.shown_once_prompts.remove(&prompt);
            }
        }
        session.asked_for_precise = false;
        session.precise_shown = false;
        session.page = None;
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
        self.ask_transform_question();
        let sources = self.frame.transform.sources.clone();
        self.put_triad_at_step(places.first().copied(), step.1, &sources);
        if let Some(base) = places.first().filter(|_| is_on(values, CLIPBOARD)) {
            self.fill_clipboard(&sources, *base);
        }
    }

    fn put_triad_at_step(
        &mut self,
        base: Option<[f64; 2]>,
        selection_ended: bool,
        sources: &[u64],
    ) {
        let middle = || self.waiting_triad_place(sources);
        let place = base.or_else(|| middle().filter(|_| selection_ended));
        if let Some(place) = place {
            self.put_triad_at_tool_step(place);
        }
    }

    /// The triad while the tool waits for the base point. A typed center of Scale starts at the
    /// origin of the sketch (scale-13); the other tools mark the geometry (copy-14, move-14).
    fn waiting_triad_place(&self, sources: &[u64]) -> Option<[f64; 2]> {
        if self.active_sketch_tool().as_deref() == Some(SCALE) {
            return Some([0.0; 2]);
        }
        self.workspace.middle_of_sketch_entities(sources)
    }

    fn fill_clipboard(&mut self, sources: &[u64], base: [f64; 2]) {
        if let Err(cause) = self.workspace.copy_sketch_geometry(sources, base) {
            self.status_message = cause.to_string();
        }
    }

    /// A switch, a policy, or the button of these tools. False for the other tools.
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
        let shown = self.sees_precise_window();
        if std::mem::replace(&mut self.frame.transform.precise_shown, shown) == shown {
            return;
        }
        if !shown && self.keeps_precise_switch() {
            return;
        }
        self.switch_transform_option(PRECISE, &PanelValue::Toggle(shown));
    }

    /// The switch is a setting that stays when the window closes.
    fn keeps_precise_switch(&mut self) -> bool {
        // The user continues with the angle (rotate-22).
        if self.is_rotating() {
            self.start_transform_value();
            return true;
        }
        // The tool closed the window itself, thus the switch stays for the next step (stretch-07).
        self.frame.transform.asked_for_precise != self.precise_switch_is_on()
    }

    fn sees_precise_window(&self) -> bool {
        let mut widgets = self.frame.accessible_widgets.iter();
        widgets.any(|it| it.role == GuiAccessibleRole::Dialog && it.label == PRECISE_WINDOW)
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
        self.follow_dimension_input_mode();
        for (field, value) in values {
            self.workspace.edit_active_tool_field(&field, value);
        }
        Ok(())
    }
}

fn is_on(values: &BTreeMap<String, PanelValue>, id: &str) -> bool {
    matches!(values.get(id), Some(PanelValue::Text(state)) if state == "on")
}
