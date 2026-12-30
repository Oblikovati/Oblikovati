// SPDX-License-Identifier: GPL-2.0-only
//! A user writes and formats the text of a sketch in the window (#4429).

use super::paragraphs::{ParagraphMark, mark_at, with_case, with_marks};
use super::*;
use crate::{GuiAccessibleRole as Role, GuiAccessibleWidget, GuiInputEvent, GuiKey, GuiModifiers};
use crate::{GuiPointerButton, GuiTextEmphasis as Emphasis};

/// The host of the window in these tests: it takes each edit, as the application does.
struct FakeTextHost {
    context: crate::test_context::TestContext,
    window: FormatTextUi,
    state: GuiCommandState,
    chosen: Vec<(&'static str, String)>,
    answer: Option<GuiTextEdit>,
}

impl FakeTextHost {
    fn new(text: &str) -> Self {
        let mut context = crate::test_context::create();
        context.io_mut().display_size = [1440., 900.];
        context.io_mut().delta_time = 1. / 60.;
        let keys = imgui::ConfigFlags::NAV_ENABLE_KEYBOARD;
        context.io_mut().config_flags.insert(keys);
        context.fonts().build_rgba32_texture();
        let editor = GuiTextEditor {
            text: GuiRichText::plain(text),
            ..Default::default()
        };
        let state = GuiCommandState {
            text_editor: Some(editor),
            sketch_text: Some(GuiSketchTextControls::default()),
            ..Default::default()
        };
        let mut host = Self {
            context,
            window: FormatTextUi::default(),
            state,
            chosen: Vec::new(),
            answer: None,
        };
        host.rest();
        host
    }

    fn frame(&mut self, events: &[GuiInputEvent]) -> Vec<GuiAccessibleWidget> {
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        let mut actions = Vec::new();
        let guard = crate::accessibility::begin_frame_capture();
        self.window
            .draw(self.context.frame(), &self.state, &mut actions);
        self.context.render();
        for action in actions {
            let GuiShellAction::EditText(edit) = action else {
                panic!("expected an edit of the text, got {action:?}");
            };
            self.take(edit);
        }
        crate::accessibility::finish_frame_capture(guard, [1.; 2])
    }

    fn take(&mut self, edit: GuiTextEdit) {
        match edit {
            GuiTextEdit::Text(text) => self.state.text_editor.as_mut().unwrap().text = text,
            GuiTextEdit::Choose(id, option) => {
                let controls = self.controls();
                match id {
                    GuiSketchTextChoice::SIZE => controls.size.clone_from(&option),
                    GuiSketchTextChoice::HORIZONTAL => controls.horizontal = "Center",
                    GuiSketchTextChoice::ROTATION => controls.rotation = option.parse().unwrap(),
                    _ => {}
                }
                self.chosen.push((id, option));
            }
            answer => {
                self.answer = Some(answer);
                self.state.text_editor = None;
            }
        }
    }

    fn controls(&mut self) -> &mut GuiSketchTextControls {
        self.state.sketch_text.as_mut().unwrap()
    }

    /// The widgets after the window took its size.
    fn rest(&mut self) -> Vec<GuiAccessibleWidget> {
        self.frame(&[]);
        self.frame(&[]);
        self.frame(&[])
    }

    fn widget(&mut self, role: Role, name: &str) -> GuiAccessibleWidget {
        let widgets = self.rest();
        let found = widgets
            .iter()
            .rfind(|it| it.role == role && it.label == name);
        found.cloned().unwrap_or_else(|| {
            let shown: Vec<_> = widgets.iter().map(|it| (it.role, &it.label)).collect();
            panic!("{role:?} {name:?}: expected in the window, got {shown:?}")
        })
    }

    fn has(&mut self, role: Role, name: &str) -> bool {
        let widgets = self.rest();
        widgets.iter().any(|it| it.role == role && it.label == name)
    }

    fn click(&mut self, role: Role, name: &str) {
        let [left, top, right, bottom] = self.widget(role, name).bounds;
        let at = [0.5 * (left + right), 0.5 * (top + bottom)];
        self.frame(&[GuiInputEvent::PointerMoved(at)]);
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }]);
        }
        // A second click soon after this one is a double click, which selects a word.
        self.context.io_mut().delta_time = 1.;
        self.frame(&[]);
        self.context.io_mut().delta_time = 1. / 60.;
    }

    fn key(&mut self, key: GuiKey) {
        for pressed in [true, false] {
            self.frame(&[GuiInputEvent::Key { key, pressed }]);
        }
    }

    fn select_all(&mut self) {
        self.click(Role::TextInput, "Text");
        self.control_a();
    }

    fn control_a(&mut self) {
        let command = cfg!(target_os = "macos"); // macOS selects all with Command.
        let control = |held| GuiModifiers {
            control: held && !command,
            super_key: held && command,
            ..Default::default()
        };
        self.frame(&[GuiInputEvent::Modifiers(control(true))]);
        self.key(GuiKey::A);
        self.frame(&[GuiInputEvent::Modifiers(control(false))]);
    }

    fn write(&mut self, text: &str) {
        self.frame(&[GuiInputEvent::Text(text.into())]);
        self.frame(&[]);
    }

    fn type_in(&mut self, field: &str, value: &str) {
        self.click(Role::TextInput, field);
        self.control_a();
        self.write(value);
        self.key(GuiKey::Tab);
    }

    fn choose(&mut self, list: &str, row: &str) {
        self.click(Role::ListItem, list);
        self.click(Role::ListItem, row);
    }

    fn value(&mut self, role: Role, name: &str) -> String {
        self.widget(role, name).value.unwrap_or_default()
    }

    fn text(&self) -> &GuiRichText {
        &self.state.text_editor.as_ref().unwrap().text
    }
}

#[test]
fn a_new_text_shows_the_defaults() {
    let mut host = FakeTextHost::new("");
    assert_eq!(host.value(Role::TextInput, "Size"), "3.05 mm");
    assert_eq!(host.value(Role::TextInput, "Width"), "100");
    assert_eq!(host.value(Role::Button, "Color"), "Purple");
    assert_eq!(host.value(Role::ListItem, "Preset"), "No Preset");
    assert_eq!(host.value(Role::ListItem, "Line Spacing"), "Single");
    assert_eq!(host.widget(Role::CheckBox, "Left").checked, Some(true));
    assert!(!host.widget(Role::CheckBox, "Stack").enabled);
    assert!(!host.widget(Role::ListItem, "Text Box Orientation").enabled);
}

#[test]
fn a_note_has_none_of_the_controls_of_a_sketch() {
    let mut host = FakeTextHost::new("Hull");
    host.state.sketch_text = None;
    assert!(host.has(Role::CheckBox, "Bold"));
    for name in ["Underline", "Bullets", "Text Box"] {
        assert!(!host.has(Role::CheckBox, name), "{name}");
    }
}

#[test]
fn selected_letters_get_each_style_a_color_and_a_width() {
    let mut host = FakeTextHost::new("ab");
    host.select_all();
    for style in ["Bold", "Underline", "Strikethrough"] {
        host.click(Role::CheckBox, style);
        assert_eq!(host.widget(Role::CheckBox, style).checked, Some(true));
    }
    host.click(Role::Button, "Color");
    host.click(Role::Button, "basic color 6 (0, 128, 255)");
    host.click(Role::Button, "OK");
    assert!(
        host.answer.is_none(),
        "OK of the colors keeps the text open"
    );
    host.type_in("Width", "50");
    let run = &host.text().runs[..];
    assert_eq!(run.len(), 1);
    assert!(run[0].bold && run[0].underline && run[0].strike_through && !run[0].italic);
    assert_eq!(
        (run[0].color, run[0].width_percent),
        (Some([0, 128, 255]), Some(50.))
    );
    assert_eq!(host.value(Role::Button, "Color"), "Blue");
    assert_eq!(host.value(Role::TextInput, "Width"), "50");
}

#[test]
fn an_empty_text_takes_the_style_of_the_next_letters() {
    let mut host = FakeTextHost::new("");
    host.click(Role::CheckBox, "Bold");
    host.click(Role::TextInput, "Text");
    host.write("a");
    host.write("b");
    assert!(host.text().has_emphasis(0..2, Emphasis::Bold));
}

#[test]
fn a_refused_width_stays_selected_for_the_correction() {
    let mut host = FakeTextHost::new("1/2");
    host.type_in("Width", "0");
    let widgets = host.rest();
    let is_told = widgets
        .iter()
        .any(|it| it.label.contains("not in the expected range"));
    assert!(is_told, "{widgets:?}");
    host.click(Role::Button, "OK");
    let field = host.widget(Role::TextInput, "Width");
    assert_eq!((field.value.as_deref(), field.focused), (Some("0"), true));
    host.write("5");
    host.write("0");
    host.key(GuiKey::Tab);
    assert_eq!(host.text().runs[0].width_percent, Some(50.));
    assert!(!host.has(Role::ModalDialog, "Text Value"));
}

#[test]
fn a_size_comes_from_the_list_or_from_the_keyboard() {
    let mut host = FakeTextHost::new("a");
    host.choose("Size", "6.10 mm");
    assert_eq!(host.value(Role::TextInput, "Size"), "6.10 mm");
    host.type_in("Size", "0");
    assert!(host.has(Role::ModalDialog, "Text Value"));
    host.click(Role::Button, "OK");
    host.type_in("Size", "6");
    assert_eq!(host.value(Role::TextInput, "Size"), "6.10 mm");
    let sizes: Vec<&str> = host.chosen.iter().map(|(_, size)| size.as_str()).collect();
    assert_eq!(
        sizes,
        ["6.10 mm", "6.10 mm"],
        "the host gets no refused size"
    );
}

#[test]
fn a_typed_size_keeps_its_unit_or_takes_the_one_of_the_document() {
    let mut units = oblikovati_foundation::UnitsOfMeasure::default();
    let sizes = GuiSketchTextControls::default().sizes;
    let read = |typed: &str, units: &_| value_field::read_size(typed, &sizes, units);
    assert_eq!(read("7", &units), Ok("7 mm".into()));
    assert_eq!(read("6 mm", &units), Ok("6 mm".into()));
    assert!(read("0", &units).unwrap_err().contains(" .01 mm"));
    assert!(read("5 deg", &units).is_err() && read("x", &units).is_err());
    units
        .set_preferred(oblikovati_foundation::Dimension::Length, "in")
        .unwrap();
    assert_eq!(read("7", &units), Ok("7 in".into()));
}

#[test]
fn only_a_selected_fraction_can_be_a_stack() {
    let mut host = FakeTextHost::new("1/2");
    assert!(!host.widget(Role::CheckBox, "Stack").enabled);
    host.select_all();
    host.click(Role::CheckBox, "Stack");
    assert!(host.text().has_emphasis(0..3, Emphasis::Stacked));
    assert_eq!(host.widget(Role::CheckBox, "Stack").checked, Some(true));
    let broken = host.text().changed_to("12");
    assert!(!broken.has_emphasis(0..1, Emphasis::Stacked));
    let longer = host.text().changed_to("1/2 in");
    assert!(longer.has_emphasis(0..3, Emphasis::Stacked));
    assert!(!longer.has_emphasis(3..4, Emphasis::Stacked));
}

#[test]
fn a_symbol_comes_after_the_letters_and_its_button_repeats_it() {
    let mut host = FakeTextHost::new("ab");
    host.select_all();
    host.key(GuiKey::End);
    host.choose("Symbol", "Diameter");
    assert_eq!(host.text().text(), "ab\u{2300}");
    host.click(Role::Button, "Diameter");
    assert_eq!(host.text().text(), "ab\u{2300}\u{2300}");
}

#[test]
fn case_changes_only_the_selected_letters() {
    let mut host = FakeTextHost::new("ab");
    host.click(Role::Button, "UPPERCASE");
    assert_eq!(host.text().text(), "ab");
    host.select_all();
    host.click(Role::Button, "UPPERCASE");
    assert_eq!(host.text().text(), "AB");
    let (text, letters) = with_case(&GuiRichText::plain("stra\u{df}e"), &(4..6), true);
    assert_eq!((text.text().as_str(), letters), ("straSSE", 4..7));
}

#[test]
fn paragraphs_get_bullets_and_then_numbers() {
    let mut host = FakeTextHost::new("a\nb");
    host.select_all();
    host.click(Role::CheckBox, "Bullets");
    assert_eq!(host.text().text(), "  \u{2022} a\n  \u{2022} b");
    host.choose("Numbering", "1. 2.");
    assert_eq!(host.text().text(), "  1. a\n  2. b");
    assert_eq!(host.widget(Role::CheckBox, "Bullets").checked, Some(false));
    assert_eq!(host.value(Role::ListItem, "Numbering"), "1. 2.");
    host.choose("Numbering", "None");
    assert_eq!(host.text().text(), "a\nb");
}

#[test]
fn each_number_style_marks_only_the_selected_paragraphs() {
    let text = GuiRichText::plain("a\n\nb\nc");
    for (mark, wanted) in [
        (ParagraphMark::LowerLetter, "a\n  a. \n  b. b\nc"),
        (ParagraphMark::UpperLetter, "a\n  A. \n  B. b\nc"),
        (ParagraphMark::LowerRoman, "a\n  i. \n  ii. b\nc"),
        (ParagraphMark::UpperRoman, "a\n  I. \n  II. b\nc"),
    ] {
        let (marked, letters) = with_marks(&text, &(2..4), Some(mark));
        assert_eq!(marked.text(), wanted);
        assert_eq!(mark_at(&marked, letters.end), Some(mark));
        let (plain, _) = with_marks(&marked, &letters, None);
        assert_eq!(plain, text);
    }
}

#[test]
fn a_list_can_start_in_an_empty_line() {
    let number = Some(ParagraphMark::Number);
    let (first, _) = with_marks(&GuiRichText::plain(""), &(0..0), number);
    assert_eq!(first.text(), "  1. ");
    let (both, letters) = with_marks(&GuiRichText::plain("a\n"), &(0..2), number);
    assert_eq!((both.text().as_str(), letters), ("  1. a\n  2. ", 0..12));
}

#[test]
fn a_live_value_stays_whole_or_becomes_text() {
    let mut host = FakeTextHost::new("");
    host.state.text_editor.as_mut().unwrap().inserted = "10.000".into();
    host.controls().inserted_source = "parameter:d0:3".into();
    host.click(Role::Button, "Insert");
    host.click(Role::Button, "Insert");
    let sources: Vec<_> = host
        .text()
        .runs
        .iter()
        .map(|run| run.field.clone())
        .collect();
    let field = |nth| {
        let source = "parameter:d0:3".into();
        Some(GuiTextField { source, nth })
    };
    assert_eq!(sources, [field(1), field(2)]);
    let bold = host.text().with_emphasis(0..1, Emphasis::Bold, true);
    assert!(bold.has_emphasis(0..6, Emphasis::Bold) && !bold.runs[1].bold);
    let more = bold.changed_to("d: 10.00010.000");
    let more = more.changed_to("d: 10.00010.000 mm");
    assert_eq!(
        more.runs.iter().filter(|run| run.field.is_some()).count(),
        2
    );
    let cut = bold.changed_to("10.0010.000");
    assert_eq!(cut.runs.iter().filter(|run| run.field.is_some()).count(), 1);
}

#[test]
fn the_text_box_turns_only_when_it_is_on() {
    let mut host = FakeTextHost::new("ab");
    host.click(Role::CheckBox, "Text Box");
    host.choose("Text Box Orientation", "Rotate 90\u{b0}");
    host.click(Role::CheckBox, "Center");
    host.click(Role::CheckBox, "Text Box");
    let wanted = [
        ("rotation", "90"),
        ("horizontal", "Center"),
        ("rotation", "0"),
    ];
    assert_eq!(
        host.chosen,
        wanted.map(|(id, option)| (id, option.to_owned()))
    );
}

#[test]
fn the_fill_starts_with_the_color_of_the_sheet() {
    let mut host = FakeTextHost::new("ab");
    host.click(Role::Button, "Background Fill");
    let swatch = "basic color 6 (0, 128, 255)";
    assert_eq!(
        host.widget(Role::CheckBox, "Sheet Color").checked,
        Some(true)
    );
    assert!(!host.widget(Role::Button, swatch).enabled);
    host.click(Role::Button, "Cancel");
    assert!(host.chosen.is_empty() && host.answer.is_none());
    host.click(Role::Button, "Background Fill");
    host.click(Role::CheckBox, "Sheet Color");
    host.click(Role::Button, swatch);
    host.click(Role::Button, "OK");
    assert_eq!(host.chosen, [("fill", "#0080ff".to_owned())]);
}

#[test]
fn a_preset_gets_a_name_in_the_place_of_the_list() {
    let mut host = FakeTextHost::new("ab");
    host.click(Role::Button, "New Preset");
    assert_eq!(host.value(Role::TextInput, "Preset Name"), "ab");
    host.key(GuiKey::Escape);
    assert!(
        host.answer.is_none(),
        "the first Escape stops only the name"
    );
    assert!(!host.has(Role::TextInput, "Preset Name"));
    host.click(Role::Button, "New Preset");
    host.control_a();
    host.write("f");
    host.key(GuiKey::Enter);
    assert_eq!(host.chosen, [("new-preset", "f".to_owned())]);
}

#[test]
fn the_settings_change_only_a_selected_preset() {
    let mut host = FakeTextHost::new("ab");
    host.click(Role::Button, "Preset Settings");
    for row in ["Save Current", "Rename Current", "Delete Current"] {
        assert!(!host.widget(Role::ListItem, row).enabled, "{row}");
    }
    for row in ["Recently Used", "No Preset"] {
        assert_eq!(
            host.widget(Role::ListItem, row).checked,
            Some(true),
            "{row}"
        );
    }
    host.key(GuiKey::Escape);
    let presets = &mut host.controls().presets;
    presets.names = vec!["g".into(), "F".into()];
    (presets.selected, presets.is_changed) = ("g".into(), true);
    assert_eq!(presets.in_order(), ["g", "F"]);
    presets.order = GuiTextPresetOrder::Name;
    assert_eq!(presets.in_order(), ["F", "g"]);
    assert_eq!(host.value(Role::ListItem, "Preset"), "*g");
    host.choose_setting("Save Current");
    host.choose_setting("Use Current Preset");
    host.choose_setting("Rename Current");
    assert_eq!(host.value(Role::TextInput, "Preset Name"), "g");
    let wanted = [
        ("save-preset", ""),
        ("new-text-preset", "Use Current Preset"),
    ];
    assert_eq!(
        host.chosen,
        wanted.map(|(id, option)| (id, option.to_owned()))
    );
}

impl FakeTextHost {
    fn choose_setting(&mut self, row: &str) {
        self.click(Role::Button, "Preset Settings");
        self.click(Role::ListItem, row);
    }
}

#[test]
fn a_new_revision_replaces_the_text_in_the_window() {
    let mut host = FakeTextHost::new("ab");
    host.state.text_editor.as_mut().unwrap().text = GuiRichText::plain("1/2");
    assert_eq!(host.value(Role::TextInput, "Text"), "ab");
    host.controls().revision = 1;
    assert_eq!(host.value(Role::TextInput, "Text"), "1/2");
}
