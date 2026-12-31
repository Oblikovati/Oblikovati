// SPDX-License-Identifier: GPL-2.0-only
//! The list in a prompt that says how often the prompt comes back.
use super::reference_line;
use crate::accessible_controls::AccessibleControls;
use crate::{GenericPropertyPanel, GuiCommandState, GuiShellAction, PropertyPanelEvent};
use imgui::{Key, Ui};
use oblikovati_command_core::{CustomViewId, PanelValue};
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptFrequency as F};

/// Wide enough for the longest choice: a clipped choice cannot be read or matched.
const LIST_WIDTH: f32 = 280.;

/// Draw the list of `prompt`, and give the action when a person chose a different frequency.
///
/// Example: `actions.extend(frequency_list(ui, state, ApplicationPrompt::SaveChanges))`.
pub(crate) fn frequency_list(
    ui: &Ui,
    state: &GuiCommandState,
    prompt: ApplicationPrompt,
) -> Option<GuiShellAction> {
    let current = state.prompts.frequency(prompt);
    let rows = PromptFrequency::ALL.map(PromptFrequency::label);
    let mut chosen = PromptFrequency::ALL.iter().position(|it| *it == current)?;
    ui.set_next_item_width(LIST_WIDTH);
    let list = ui.drop_list(format!("##frequency-{prompt:?}"), current.label());
    let changed = list.name("Show this message").choose(&mut chosen, &rows);
    changed.then(|| GuiShellAction::SetPromptFrequency {
        prompt,
        frequency: PromptFrequency::ALL[chosen],
    })
}

/// The field of a question page in the property panel that gives the frequency of the question.
pub const QUESTION_FREQUENCY: &str = "question_frequency";

/// The identity of the view with this list, for a question that has the frequency `shown`.
///
/// # Example
/// ```
/// use oblikovati_foundation::PromptFrequency;
/// let view = oblikovati_gui::question_frequency_view(PromptFrequency::AlwaysShow);
/// assert_eq!(view.0, "question_frequency:Always show this message");
/// ```
pub fn question_frequency_view(shown: PromptFrequency) -> CustomViewId {
    CustomViewId(format!("{QUESTION_FREQUENCY}:{}", shown.label()))
}

/// False for a frequency that is gray for a prompt that is a question page of a sketch tool. Move
/// has its own window for the question about constraints, which permits each frequency.
///
/// Example: `question_permits(ApplicationPrompt::SaveChanges, PromptFrequency::AlwaysShow)`.
pub(crate) const fn question_permits(
    prompt: ApplicationPrompt,
    frequency: PromptFrequency,
) -> bool {
    !matches!(prompt, ApplicationPrompt::RelaxSketchDimensions) || !is_gray_on_page(frequency)
}

const fn is_gray_on_page(frequency: PromptFrequency) -> bool {
    matches!(frequency, F::OncePerOperation | F::SuppressPermanently)
}

/// Draw the list of a question page, and give the change of its field. A page is a part of one
/// operation, and its answer can always be wrong for the next sketch: thus the choices for one
/// operation and for ever are gray (stretch-30, scale-26).
fn question_frequency_list(ui: &Ui, view: &CustomViewId) -> Option<PropertyPanelEvent> {
    let shown = view.0.strip_prefix(QUESTION_FREQUENCY)?.strip_prefix(':')?;
    ui.set_next_item_width(LIST_WIDTH);
    let list = ui.drop_list(format!("##{QUESTION_FREQUENCY}"), shown);
    let _list = list.name(shown).open()?;
    let mut chosen = None;
    for frequency in PromptFrequency::ALL {
        if is_row_chosen(ui, frequency, shown) {
            chosen = Some(frequency);
        }
    }
    let value = PanelValue::Choice(chosen?.label().into());
    Some(PropertyPanelEvent::FieldChanged {
        field_id: QUESTION_FREQUENCY.into(),
        value,
    })
}

fn is_row_chosen(ui: &Ui, frequency: PromptFrequency, shown: &str) -> bool {
    let row = ui.choice_row_config(frequency.label());
    let row = row.disabled(is_gray_on_page(frequency));
    if row.selected(frequency.label() == shown).build() {
        return true;
    }
    // The list takes only the space bar from the keyboard (scale-26).
    let is_taken = ui.is_item_focused() && is_return_pressed(ui);
    if is_taken {
        ui.close_current_popup();
    }
    is_taken
}

fn is_return_pressed(ui: &Ui) -> bool {
    [Key::Enter, Key::KeypadEnter]
        .into_iter()
        .any(|key| ui.is_key_pressed_no_repeat(key))
}

/// Draw the property panel, also when it shows a question with this list.
pub(crate) fn draw_question_panel(
    ui: &Ui,
    panel: &mut GenericPropertyPanel,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let mut chosen = None;
    let mut list = |ui: &Ui, view: &CustomViewId| {
        if !reference_line::draw(ui, view) {
            chosen = chosen.take().or(question_frequency_list(ui, view));
        }
    };
    panel.draw(ui, Some(&mut list), events);
    if chosen.is_some() {
        // Return in the list is not an answer to the question.
        events.retain(|event| *event != PropertyPanelEvent::Confirm);
    }
    events.extend(chosen);
}

/// The frequency that a person chose in an open prompt; it counts only when the answer is OK.
#[derive(Default)]
pub(crate) struct WaitingFrequency {
    chosen: PromptFrequency,
    /// The list is open now, or was open in the frame before.
    list_open: [bool; 2],
}

impl WaitingFrequency {
    /// Start with the frequency in use when the prompt opens.
    ///
    /// Example: `WaitingFrequency::of(state, ApplicationPrompt::SuppressComponent)`.
    pub(crate) fn of(state: &GuiCommandState, prompt: ApplicationPrompt) -> Self {
        Self {
            chosen: state.prompts.frequency(prompt),
            list_open: [false; 2],
        }
    }

    /// Draw the list of the choices; a choice changes only this value.
    pub(crate) fn draw(&mut self, ui: &Ui, prompt: ApplicationPrompt) {
        let shown = self.chosen.label();
        self.list_open = [false, self.list_open[0]];
        let list = ui.drop_list(format!("##waiting-{prompt:?}"), shown);
        let Some(_list) = list.name(shown).open() else {
            return;
        };
        self.list_open[0] = true;
        for frequency in PromptFrequency::ALL {
            let row = ui.choice_row_config(frequency.label());
            if row.selected(frequency == self.chosen).build() {
                self.chosen = frequency;
            }
        }
    }

    /// Escape closes the prompt. While the list is open, Escape closes only the list.
    pub(crate) fn escapes_prompt(&self, ui: &Ui) -> bool {
        self.list_open == [false; 2] && ui.is_key_pressed_no_repeat(Key::Escape)
    }

    /// The change to keep after OK; `None` when the frequency is the one in use.
    pub(crate) fn accepted(
        &self,
        state: &GuiCommandState,
        prompt: ApplicationPrompt,
    ) -> Option<GuiShellAction> {
        let frequency = self.chosen;
        (frequency != state.prompts.frequency(prompt))
            .then_some(GuiShellAction::SetPromptFrequency { prompt, frequency })
    }
}
