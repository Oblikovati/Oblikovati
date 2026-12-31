// SPDX-License-Identifier: GPL-2.0-only
//! A click on another dimension puts its name into the open editor (stretch-41, #4430).

use super::{GuiDimensionEdit, GuiDimensionValueEditor};
use imgui::{InputTextCallbackHandler, TextCallbackData};
use std::ops::Range;

/// The place in the text of the editor that the next name goes to.
#[derive(Default)]
pub(super) struct NamePlace {
    selected: Range<usize>,
    /// The name of the clicked dimension, until the field lets go of its text.
    waiting: Option<String>,
    /// The field selects its full text when it gets the keys. After a name, the user continues the
    /// expression, thus the cursor goes to the end.
    to_end: bool,
}

/// Read the selection of the field while it has the keys.
pub(super) struct FollowSelection<'a>(pub(super) &'a mut NamePlace);

impl InputTextCallbackHandler for FollowSelection<'_> {
    fn on_always(&mut self, mut data: TextCallbackData) {
        if std::mem::take(&mut self.0.to_end) {
            data.clear_selection();
            let end = data.str().len();
            data.set_cursor_pos(end);
        }
        let cursor = data.cursor_pos();
        self.0.selected = match data.has_selection() {
            true => data.selection(),
            false => cursor..cursor,
        };
    }
}

impl NamePlace {
    /// A new edit starts with its full text selected.
    pub(super) fn of(text: &str) -> Self {
        Self {
            selected: 0..text.len(),
            ..Self::default()
        }
    }

    /// Put the waiting name in place of the selection; false when no name waits.
    fn insert(&mut self, text: &mut String) -> bool {
        let Some(name) = self.waiting.take() else {
            return false;
        };
        let end = text.len()..text.len();
        let is_inside = text.get(self.selected.clone()).is_some();
        let place = if is_inside {
            self.selected.clone()
        } else {
            end
        };
        text.replace_range(place, &name);
        self.to_end = true;
        true
    }
}

impl GuiDimensionValueEditor {
    /// The open editor can take the name of the dimension `clicked`.
    pub(super) fn takes_name_of(&self, clicked: &GuiDimensionEdit) -> bool {
        self.open.as_ref().is_some_and(|edit| {
            !edit.driven && (edit.sketch, edit.constraint) != (clicked.sketch, clicked.constraint)
        })
    }

    pub(super) fn take_name(&mut self, clicked: &GuiDimensionEdit) {
        self.name_place.waiting = Some(clicked.name.clone());
    }

    /// The field writes its own text while it has the keys, thus the name waits until the click
    /// takes them away.
    pub(super) fn insert_waiting_name(&mut self, field_is_active: bool) {
        if !field_is_active && self.name_place.insert(&mut self.text) {
            self.focus = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GuiDimensionEdit, GuiDimensionValueEditor};

    fn dimension(constraint: u64, expression: &str) -> GuiDimensionEdit {
        GuiDimensionEdit {
            sketch: 1,
            constraint,
            name: format!("d{constraint}"),
            expression: expression.into(),
            driven: false,
        }
    }

    #[test]
    fn a_clicked_dimension_replaces_the_selected_text_of_the_open_editor() {
        let mut editor = GuiDimensionValueEditor::default();
        let clicked = dimension(129, "80 mm");
        assert!(!editor.takes_name_of(&clicked), "no editor is open");
        editor.start(dimension(150, "50 mm * 2"), [0.; 2]);
        assert!(editor.takes_name_of(&clicked));
        assert!(!editor.takes_name_of(&dimension(150, "50 mm * 2")));
        editor.take_name(&clicked);
        editor.insert_waiting_name(true);
        assert_eq!(editor.text, "50 mm * 2", "the field still has the keys");
        editor.insert_waiting_name(false);
        assert_eq!(editor.text, "d129");
        assert!(editor.focus);
    }

    #[test]
    fn a_name_goes_to_the_cursor() {
        let mut editor = GuiDimensionValueEditor::default();
        editor.start(dimension(150, "2 * "), [0.; 2]);
        editor.name_place.selected = 4..4;
        editor.take_name(&dimension(129, "80 mm"));
        editor.insert_waiting_name(false);
        assert_eq!(editor.text, "2 * d129");
    }

    #[test]
    fn a_driven_dimension_takes_no_name() {
        let mut editor = GuiDimensionValueEditor::default();
        let driven = GuiDimensionEdit {
            driven: true,
            ..dimension(150, "50 mm")
        };
        editor.start(driven, [0.; 2]);
        assert!(!editor.takes_name_of(&dimension(129, "80 mm")));
    }
}
