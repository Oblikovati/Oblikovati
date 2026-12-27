// SPDX-License-Identifier: GPL-2.0-only
//! A pointer uses the controls of the Create In-Place Component window by their names (#4433).

use super::types::*;
use super::*;
use crate::{
    GuiAccessibleWidget, GuiInputEvent, GuiPointerButton, GuiProjectTemplate, GuiTemplateFolder,
    GuiTemplateKind, GuiTemplateUnits,
};

const DISPLAY: [f32; 2] = [1280., 720.];

struct WindowFixture {
    context: crate::test_context::TestContext,
    window: ComponentCreationUi,
    state: GuiCommandState,
    actions: Vec<GuiShellAction>,
    widgets: Vec<GuiAccessibleWidget>,
}

fn template(title: &str, kind: GuiTemplateKind, extension: &str) -> GuiProjectTemplate {
    GuiProjectTemplate {
        path: format!("/templates/Metric/{title}.{extension}").into(),
        title: title.into(),
        folder: GuiTemplateFolder::Units(GuiTemplateUnits::Metric),
        kind,
        length_unit: "mm",
        size: 1,
        material: None,
        sheet_preview: None,
    }
}

impl WindowFixture {
    fn new() -> Self {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.io_mut().display_size = DISPLAY;
        context.fonts().build_rgba32_texture();
        let templates = vec![
            template("Sheet Metal (mm)", GuiTemplateKind::SheetMetal, "opd"),
            template("Standard (mm)", GuiTemplateKind::Part, "opd"),
            template("Standard Assembly", GuiTemplateKind::Assembly, "oad"),
            template("Standard Drawing", GuiTemplateKind::Drawing, "odd"),
        ];
        let mut fixture = Self {
            context,
            window: ComponentCreationUi::default(),
            state: GuiCommandState {
                project_templates: templates.into(),
                component_creation: Some(GuiComponentCreation {
                    request: 1,
                    taken_names: vec!["Part1:1".into(), "Component1:1".into()],
                    location: "/work".into(),
                    constrain_to_plane: true,
                    refusal: None,
                }),
                ..Default::default()
            },
            actions: Vec::new(),
            widgets: Vec::new(),
        };
        fixture.settle();
        fixture
    }

    fn frame(&mut self, events: &[GuiInputEvent]) {
        self.context.io_mut().delta_time = 1. / 60.;
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        self.window.sync_before_docking(&self.state);
        let capture = crate::accessibility::begin_frame_capture();
        let ui = self.context.frame();
        self.window.draw(ui, &self.state, &mut self.actions);
        self.context.render();
        self.widgets = crate::accessibility::finish_frame_capture(capture, [1.; 2]);
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            self.frame(&[]);
        }
    }

    /// The last widget is the one in front, for example in a message.
    fn widget(&self, name: &str) -> &GuiAccessibleWidget {
        let found = self.widgets.iter().rfind(|it| it.label == name);
        found.unwrap_or_else(|| panic!("no {name:?} in {:?}", self.names()))
    }

    fn names(&self) -> Vec<&str> {
        self.widgets.iter().map(|it| it.label.as_str()).collect()
    }

    fn shows(&self, name: &str) -> bool {
        self.widgets.iter().any(|it| it.label == name)
    }

    fn field(&self, name: &str) -> Option<&str> {
        let found = self.widgets.iter().rfind(|it| it.label == name);
        found.and_then(|it| it.value.as_deref())
    }

    fn click(&mut self, name: &str) {
        let [left, top, right, bottom] = self.widget(name).bounds;
        let at = [
            f32::midpoint(left, right).min(left + 12.),
            f32::midpoint(top, bottom),
        ];
        self.frame(&[GuiInputEvent::PointerMoved(at)]);
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }]);
        }
        self.settle();
    }

    fn press(&mut self, key: crate::GuiKey) {
        for pressed in [true, false] {
            self.frame(&[GuiInputEvent::Key { key, pressed }]);
        }
        self.settle();
    }

    fn created(&self) -> &GuiNewComponent {
        match self.actions.last() {
            Some(GuiShellAction::ComponentCreation(Action::Create(component))) => component,
            other => panic!("expected a new component, got {other:?}"),
        }
    }
}

const PLANE: &str = "Constrain sketch plane to selected face or plane";

#[test]
fn ok_sends_the_standard_part_with_the_next_free_name() {
    let mut fixture = WindowFixture::new();
    assert!(fixture.shows("Template: Metric/Standard (mm).opd"));
    fixture.click("OK");
    let made = fixture.created();
    assert_eq!(
        (made.name.as_str(), &made.structure),
        ("Part2", &BOM_NORMAL)
    );
    let GuiComponentSource::File {
        template,
        location,
        constrain_to_plane,
    } = &made.source
    else {
        panic!("expected a component with a file, got {made:?}");
    };
    assert_eq!(
        (template.title.as_str(), location.as_str()),
        ("Standard (mm)", "/work")
    );
    assert!(constrain_to_plane);
}

#[test]
fn a_virtual_component_keeps_the_values_of_the_file() {
    let mut fixture = WindowFixture::new();
    fixture.click("Virtual Component");
    assert_eq!(fixture.field("New Component Name"), Some("Component2"));
    for name in [
        "Template",
        "Template: Metric/Standard (mm).opd",
        "New File Location",
        PLANE,
    ] {
        assert!(!fixture.widget(name).enabled, "{name}");
    }
    assert_eq!(fixture.widget(PLANE).checked, Some(true));
    fixture.click("Virtual Component");
    assert_eq!(fixture.field("New Component Name"), Some("Part2"));
    assert!(fixture.widget(PLANE).enabled);
}

#[test]
fn an_empty_name_gives_a_message_and_keeps_the_window() {
    let mut fixture = WindowFixture::new();
    // The name is selected when the window opens, thus one key clears it.
    fixture.press(crate::GuiKey::Backspace);
    fixture.click("OK");
    assert!(fixture.shows(EMPTY_NAME), "{:?}", fixture.names());
    fixture.click("Help");
    assert!(fixture.shows(NAME_HELP));
    fixture.click("OK");
    assert!(!fixture.shows(EMPTY_NAME));
    assert_eq!(fixture.field("New Component Name"), Some(""));
    assert!(fixture.actions.is_empty(), "{:?}", fixture.actions);
}

#[test]
fn the_template_window_needs_a_choice_before_ok() {
    let mut fixture = WindowFixture::new();
    fixture.click("Browse Templates");
    assert!(!fixture.widget("OK").enabled);
    assert!(
        !fixture.shows("Standard Drawing"),
        "a drawing is not a component"
    );
    fixture.click("Metric");
    fixture.click("Standard Assembly");
    assert!(fixture.widget("OK").enabled);
    fixture.click("OK");
    assert!(!fixture.shows("Open Template"));
    assert_eq!(fixture.field("New Component Name"), Some("Assembly1"));
    assert!(
        !fixture.widget(PLANE).enabled,
        "an assembly has no sketch plane"
    );
}

#[test]
fn the_folder_window_has_the_name_of_the_component_and_cancel_changes_nothing() {
    let mut fixture = WindowFixture::new();
    fixture.click("Browse Location");
    assert!(fixture.shows("Save As"), "{:?}", fixture.names());
    fixture.click("Cancel");
    assert!(!fixture.shows("Save As"));
    assert_eq!(fixture.field("New File Location"), Some("/work"));
    assert_eq!(fixture.field("New Component Name"), Some("Part2"));
}

#[test]
fn a_change_between_part_and_assembly_restores_the_part_name() {
    let mut fixture = WindowFixture::new();
    let draft = &mut fixture.window.draft;
    draft.name = "Cover".into();
    draft.structure = BOM_PURCHASED;
    draft.choose_template(2);
    assert_eq!(
        (draft.name.as_str(), &draft.structure),
        ("Assembly1", &BOM_NORMAL)
    );
    draft.choose_template(1);
    assert_eq!(draft.name, "Cover");
}

#[test]
fn cancel_and_a_refusal_come_from_and_go_to_the_host() {
    let mut fixture = WindowFixture::new();
    let window = fixture.state.component_creation.as_mut().unwrap();
    window.refusal = Some("the file exists".into());
    fixture.settle();
    assert!(fixture.shows("the file exists"));
    fixture.click("Cancel");
    let cancel = GuiShellAction::ComponentCreation(Action::Cancel);
    assert_eq!(fixture.actions, [cancel]);
}
