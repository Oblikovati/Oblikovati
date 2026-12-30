// SPDX-License-Identifier: GPL-2.0-only
//! A user finds, assigns and edits a material in the Material Browser (#4429).

use super::asset_display::{RowDisplay, RowOrder, Usage, counted};
use super::material_browser::MaterialBrowserUi;
use super::material_rows::{of_document, of_library};
use super::material_types::GuiMaterialAction;
use crate::{GuiAccessibleRole as Role, GuiAccessibleWidget, GuiAssetChoice, GuiAssetLibrary};
use crate::{GuiCommandState, GuiInputEvent, GuiModelBrowser, GuiPartAssetKind};
use crate::{GuiPointerButton, GuiShellAction};

const LIBRARY: &str = "Oblikovati Material Library";

fn material(id: &str, name: &str, category: Option<&'static str>) -> GuiAssetChoice {
    GuiAssetChoice {
        id: id.into(),
        name: name.into(),
        category,
        library: Some(GuiAssetLibrary::Shipped),
        ..Default::default()
    }
}

/// Steel is assigned and the document has a copy, brass is in the document only, copper is a
/// material of the project.
fn part() -> GuiModelBrowser {
    let steel = GuiAssetChoice {
        document: true,
        ..material("steel", "Steel", Some("Metal"))
    };
    let brass = GuiAssetChoice {
        document: true,
        library: None,
        ..material("brass", "Brass", Some("Metal"))
    };
    let copper = GuiAssetChoice {
        library: Some(GuiAssetLibrary::Project),
        ..material("copper", "Copper", Some("Metal"))
    };
    GuiModelBrowser {
        materials: vec![
            steel,
            material("oak", "Oak", Some("Wood")),
            material("generic", "Generic", None),
            brass,
            copper,
        ],
        part_material: Some("steel".into()),
        ..Default::default()
    }
}

fn names(rows: &[super::material_rows::MaterialRow<'_>]) -> Vec<String> {
    rows.iter().map(|row| row.choice.name.clone()).collect()
}

#[test]
fn the_document_has_its_own_materials_and_the_assigned_one() {
    let (part, mut display) = (part(), RowDisplay::default());
    let shown = |display: &RowDisplay| names(&of_document(&part, display, ""));
    assert_eq!(shown(&display), ["Brass", "Steel"]);
    display.usage = Usage::Used;
    assert_eq!(shown(&display), ["Steel"]);
    display.usage = Usage::Unused;
    assert_eq!(shown(&display), ["Brass"]);
}

#[test]
fn a_library_shows_its_own_rows_by_category_and_by_search() {
    let (part, display) = (part(), RowDisplay::default());
    let found = |library, search| names(&of_library(&part, &display, library, search));
    assert_eq!(found("Project Library", ""), ["Copper"]);
    assert_eq!(found(LIBRARY, "metal"), ["Steel"]);
    assert_eq!(found(LIBRARY, " WOOD "), ["Oak"]);
    let all = of_library(&part, &display, LIBRARY, "");
    let expected = [("Metal", 1), ("Other", 1), ("Wood", 1)];
    let expected = expected.map(|(name, count)| (name.to_owned(), count));
    assert_eq!(counted(all.iter().map(|row| row.category())), expected);
}

#[test]
fn the_rows_can_be_in_the_order_of_their_categories() {
    let (part, mut display) = (part(), RowDisplay::default());
    display.order = RowOrder::Category;
    let rows = of_library(&part, &display, LIBRARY, "");
    assert_eq!(names(&rows), ["Steel", "Generic", "Oak"]);
}

/// The host of the window in these tests: it records each request.
struct FakeMaterialHost {
    context: crate::test_context::TestContext,
    window: MaterialBrowserUi,
    state: GuiCommandState,
    actions: Vec<GuiShellAction>,
}

impl FakeMaterialHost {
    fn new() -> Self {
        let mut context = crate::test_context::create();
        context.io_mut().display_size = [1440., 900.];
        context.io_mut().delta_time = 1. / 60.;
        context.fonts().build_rgba32_texture();
        let mut window = MaterialBrowserUi::default();
        window.set_open(true);
        let state = GuiCommandState {
            document: Some(7),
            browser: Some(part()),
            orientation_selection_available: true,
            ..Default::default()
        };
        Self {
            context,
            window,
            state,
            actions: Vec::new(),
        }
    }

    fn frame(&mut self, events: &[GuiInputEvent]) -> Vec<GuiAccessibleWidget> {
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        let guard = crate::accessibility::begin_frame_capture();
        let ui = self.context.frame();
        self.window.draw(ui, &self.state, &mut self.actions);
        self.context.render();
        crate::accessibility::finish_frame_capture(guard, [1.; 2])
    }

    fn rest(&mut self) -> Vec<GuiAccessibleWidget> {
        self.frame(&[]);
        self.frame(&[]);
        self.frame(&[])
    }

    fn widget(&mut self, role: Role, name: &str) -> GuiAccessibleWidget {
        let widgets = self.rest();
        let is_it = |it: &&GuiAccessibleWidget| it.role == role && it.label == name;
        let found = widgets.iter().find(is_it).cloned();
        found.unwrap_or_else(|| {
            let shown: Vec<_> = widgets.iter().map(|it| (it.role, &it.label)).collect();
            panic!("{role:?} {name:?}: expected in the window, got {shown:?}")
        })
    }

    fn press(&mut self, role: Role, name: &str, button: GuiPointerButton) {
        let [left, top, right, bottom] = self.widget(role, name).bounds;
        let at = [0.5 * (left + right), 0.5 * (top + bottom)];
        self.frame(&[GuiInputEvent::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }]);
        }
    }

    fn click(&mut self, role: Role, name: &str) {
        self.press(role, name, GuiPointerButton::Left);
    }
}

#[test]
fn a_row_tells_its_library_and_its_category() {
    let mut host = FakeMaterialHost::new();
    assert!(
        !host
            .widget(Role::Dialog, "Material Browser")
            .label
            .is_empty()
    );
    let oak = host.widget(Role::ListItem, "Oak");
    assert_eq!(
        oak.value.as_deref(),
        Some("Oblikovati Material Library, Wood")
    );
    let steel = host.widget(Role::ListItem, "Steel");
    assert_eq!(steel.value.as_deref(), Some("Metal"));
}

#[test]
fn the_menu_of_a_row_assigns_the_material_to_the_part() {
    let mut host = FakeMaterialHost::new();
    host.press(Role::ListItem, "Oak", GuiPointerButton::Right);
    host.click(Role::ListItem, "Assign to Selection");
    let expected = GuiShellAction::AssignPartAsset {
        document: 7,
        kind: GuiPartAssetKind::Material,
        id: "oak".into(),
    };
    assert_eq!(host.actions, [expected]);
}

#[test]
fn a_selected_row_of_the_document_opens_its_editor() {
    let mut host = FakeMaterialHost::new();
    host.click(Role::ListItem, "Steel");
    host.click(Role::Button, "Edit Material");
    let open = GuiMaterialAction::Open("steel".into());
    assert_eq!(host.actions, [GuiShellAction::Material(open)]);
}

#[test]
fn an_assigned_material_without_a_copy_in_the_document_has_no_editor() {
    let mut host = FakeMaterialHost::new();
    let part = host.state.browser.as_mut().unwrap();
    part.part_material = Some("oak".into());
    // The document region is above the library region, thus its row comes first.
    host.click(Role::ListItem, "Oak");
    let widgets = host.rest();
    assert!(widgets.iter().all(|it| it.label != "Edit Material"));
}

#[test]
fn the_close_button_ends_the_command_of_the_window() {
    let mut host = FakeMaterialHost::new();
    host.click(Role::Button, "Close Browser");
    let cancel = GuiShellAction::RunCommand("Tool.Cancel".into());
    assert_eq!(host.actions, [cancel]);
    let widgets = host.rest();
    assert!(widgets.iter().all(|it| it.label != "Material Browser"));
}

#[test]
fn a_window_without_a_part_says_what_to_do() {
    let mut host = FakeMaterialHost::new();
    host.state.browser = None;
    let widgets = host.rest();
    let says = |it: &GuiAccessibleWidget| it.label == "Open a part to see its materials";
    assert!(widgets.iter().any(says));
}

#[test]
fn a_smaller_picture_and_another_library_come_from_the_menus() {
    let mut host = FakeMaterialHost::new();
    let height = |widget: GuiAccessibleWidget| widget.bounds[3] - widget.bounds[1];
    let before = height(host.widget(Role::ListItem, "Oak"));
    host.click(Role::Button, "Library Display");
    host.click(Role::ListItem, "Text View");
    let after = height(host.widget(Role::ListItem, "Oak"));
    assert!(after < before, "expected less than {before}, got {after}");
    host.click(Role::ListItem, "Library");
    host.click(Role::ListItem, "Project Library");
    assert!(host.widget(Role::ListItem, "Copper").value.is_some());
}
