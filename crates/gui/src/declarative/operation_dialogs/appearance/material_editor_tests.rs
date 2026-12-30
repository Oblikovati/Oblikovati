// SPDX-License-Identifier: GPL-2.0-only
//! The Material Editor shows the material of the host, and sends the changes to it (#4429).

use super::material_editor::{MaterialEditorUi, MaterialTab};
use super::material_types::{
    GuiMaterial, GuiMaterialAction as Ask, GuiMaterialBehavior, GuiMaterialEditor,
    GuiMaterialPhysics,
};
use crate::{GuiAccessibleRole as Role, GuiAccessibleWidget, GuiInputEvent, GuiPointerButton};

/// The host of the window: it keeps one material, and it refuses a material without a name.
struct FakeMaterialStore {
    context: crate::test_context::TestContext,
    window: MaterialEditorUi,
    editor: Option<GuiMaterialEditor>,
    asked: Vec<Ask>,
}

impl FakeMaterialStore {
    fn new() -> Self {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1440., 900.];
        context.io_mut().delta_time = 1. / 60.;
        context.fonts().build_rgba32_texture();
        let physical = GuiMaterialPhysics {
            density: 7.85,
            ..Default::default()
        };
        let material = GuiMaterial {
            id: "steel".into(),
            name: "Steel".into(),
            description: "Cold rolled".into(),
            physical,
            ..Default::default()
        };
        let editor = GuiMaterialEditor {
            material,
            ..Default::default()
        };
        Self {
            context,
            window: MaterialEditorUi::default(),
            editor: Some(editor),
            asked: Vec::new(),
        }
    }

    fn frame(&mut self, events: &[GuiInputEvent]) -> Vec<GuiAccessibleWidget> {
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        let guard = crate::accessibility::begin_frame_capture();
        let ui = self.context.frame();
        let asked = self.window.draw(ui, self.editor.as_ref());
        self.context.render();
        if let Some(asked) = asked {
            self.take(&asked);
            self.asked.push(asked);
        }
        crate::accessibility::finish_frame_capture(guard, [1.; 2])
    }

    fn take(&mut self, asked: &Ask) {
        let editor = self.editor.as_mut().expect("an open editor");
        match asked {
            Ask::Apply(it) | Ask::Accept(it) if it.name.is_empty() => {
                editor.refusal = "name \"\": expected a name".into();
            }
            Ask::Apply(material) => editor.material = (**material).clone(),
            _ => self.editor = None,
        }
    }

    fn widgets(&mut self) -> Vec<GuiAccessibleWidget> {
        self.frame(&[]);
        self.frame(&[]);
        self.frame(&[])
    }

    fn widget(&mut self, role: Role, name: &str) -> GuiAccessibleWidget {
        let widgets = self.widgets();
        let is_it = |it: &&GuiAccessibleWidget| it.role == role && it.label == name;
        let shown = || {
            widgets
                .iter()
                .map(|it| (it.role, &it.label))
                .collect::<Vec<_>>()
        };
        let message = || {
            panic!(
                "{role:?} {name:?}: expected in the window, got {:?}",
                shown()
            )
        };
        widgets.iter().rfind(is_it).cloned().unwrap_or_else(message)
    }

    fn click(&mut self, role: Role, name: &str) {
        let [left, top, right, bottom] = self.widget(role, name).bounds;
        let place = [0.5 * (left + right), 0.5 * (top + bottom)];
        self.frame(&[GuiInputEvent::PointerMoved(place)]);
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }]);
        }
    }

    fn write(&mut self, field: &str, text: &str) {
        self.click(Role::TextInput, field);
        self.frame(&[GuiInputEvent::Text(text.into())]);
    }

    fn can_accept(&mut self) -> [bool; 2] {
        ["OK", "Apply"].map(|name| self.widget(Role::Button, name).enabled)
    }
}

#[test]
fn the_window_has_the_values_of_the_host_and_no_change() {
    let mut store = FakeMaterialStore::new();
    let description = store.widget(Role::TextInput, "Description");
    assert_eq!(description.value.as_deref(), Some("Cold rolled"));
    assert_eq!(store.can_accept(), [false; 2]);
    for tab in MaterialTab::ALL {
        store.click(Role::Button, tab.label());
        assert_eq!(store.widget(Role::Button, tab.label()).checked, Some(true));
    }
    store.click(Role::Button, "Cancel");
    assert_eq!(store.asked, [Ask::Close]);
}

#[test]
fn apply_sends_the_change_and_the_next_edit_starts_from_the_new_value() {
    let mut store = FakeMaterialStore::new();
    store.write("Keywords", "sheet");
    assert_eq!(store.can_accept(), [true; 2]);
    store.click(Role::Button, "Apply");
    assert!(matches!(&store.asked[..], [Ask::Apply(it)] if it.keywords == "sheet"));
    assert_eq!(store.can_accept(), [false; 2]);
    let keywords = store.widget(Role::TextInput, "Keywords");
    assert_eq!(keywords.value.as_deref(), Some("sheet"));
}

#[test]
fn a_refused_change_stays_in_the_window_with_its_cause() {
    let mut store = FakeMaterialStore::new();
    let editor = store.editor.as_mut().unwrap();
    editor.material.name.clear();
    store.write("Keywords", "sheet");
    store.click(Role::Button, "OK");
    store.widget(Role::StaticText, "name \"\": expected a name");
    assert_eq!(store.can_accept(), [true; 2]);
}

#[test]
fn a_close_with_changes_asks_first() {
    for (answer, expected) in [("Yes", "accept"), ("No", "close"), ("Cancel", "nothing")] {
        let mut store = FakeMaterialStore::new();
        store.write("Keywords", "sheet");
        store.click(Role::Button, "Cancel");
        assert_eq!(store.asked, []);
        store.click(Role::Button, answer);
        let asked = match store.asked.pop() {
            Some(Ask::Accept(material)) if material.keywords == "sheet" => "accept",
            Some(Ask::Close) => "close",
            None => "nothing",
            other => panic!("{answer}: expected {expected}, got {other:?}"),
        };
        assert_eq!(asked, expected);
        assert_eq!(store.editor.is_some(), answer == "Cancel");
    }
}

#[test]
fn an_orthotropic_material_has_a_value_for_each_direction() {
    let mut store = FakeMaterialStore::new();
    let editor = store.editor.as_mut().unwrap();
    editor.material.physical.behavior = GuiMaterialBehavior::Orthotropic;
    store.click(Role::Button, "Physical");
    let widgets = store.widgets();
    for name in ["Thermal Conductivity Y", "Thermal Expansion Z"] {
        assert!(widgets.iter().any(|it| it.label == name), "{name}");
    }
}

/// The head converts with 1e6 for each meter: 1.2e-5 shows as 12.
#[test]
fn a_thermal_expansion_shows_the_unit_of_its_number() {
    let mut store = FakeMaterialStore::new();
    let editor = store.editor.as_mut().unwrap();
    editor.material.physical.behavior = GuiMaterialBehavior::Orthotropic;
    editor.material.physical.thermal_expansion = [12.; 3];
    store.click(Role::Button, "Physical");
    let field = store.widget(Role::TextInput, "Thermal Expansion Z");
    assert_eq!(field.value.as_deref(), Some("12.00 µm/(m*C)"));
}

#[test]
fn the_look_of_the_appearance_is_only_shown() {
    let mut store = FakeMaterialStore::new();
    let editor = store.editor.as_mut().unwrap();
    editor.material.appearance.color = "RGB(1, 2, 3)".into();
    editor.material.appearance.tint_enabled = true;
    store.click(Role::Button, "Appearance");
    let color = store.widget(Role::StaticText, "Color");
    assert_eq!(color.value.as_deref(), Some("RGB(1, 2, 3)"));
    let tint = store.widget(Role::CheckBox, "Enable Tint");
    assert_eq!((tint.enabled, tint.checked), (false, Some(true)));
    assert!(!store.widget(Role::Button, "Preview Options").enabled);
    store.click(Role::CheckBox, "Enable Tint");
    assert_eq!(store.can_accept(), [false; 2]);
}
