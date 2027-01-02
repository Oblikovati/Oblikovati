// SPDX-License-Identifier: GPL-2.0-only
//! A user edits the table of the model states of a part with one extrusion (#4429).

use super::draft::{COMPUTE, SUPPRESS};
use super::*;
use crate::declarative::view_models::part_views::GuiModelStateMember;
use crate::{GuiAccessibleRole as Role, GuiAccessibleWidget, GuiInputEvent, GuiKey};
use crate::{GuiModifiers, GuiPointerButton};
use oblikovati_api::types::ModelStatePropertyKey;
use oblikovati_api::wire::{
    ModelStateTableDiagnostic, ModelStateTableFeatureChoice, ModelStateTableParameterChoice,
    ModelStateTablePropertyChoice,
};

const EXTRUSION: ColumnKey = ColumnKey::Suppression(1);
const D0: ColumnKey = ColumnKey::Parameter(5);
const NO_PART: &str = "model state table: expected an open part";

fn member(id: u64) -> ModelStateTableRowRef {
    ModelStateTableRowRef {
        member_id: id,
        ..Default::default()
    }
}

fn states() -> GuiModelStateMembers {
    let state = |id, name: &str| GuiModelStateMember {
        id,
        name: name.into(),
        primary: id == 1,
    };
    GuiModelStateMembers {
        active_id: 3,
        members: vec![
            state(1, "Primary"),
            state(2, "Capture State"),
            state(3, "Copy State"),
        ],
        ..Default::default()
    }
}

/// The table of the document: Copy State is active, and no column is in the table.
fn view() -> ModelStateTableView {
    ModelStateTableView {
        generation: 9,
        available_features: Some(vec![ModelStateTableFeatureChoice {
            id: 1,
            name: "Extrusion1".into(),
            base_suppressed: false,
        }]),
        available_parameters: Some(vec![ModelStateTableParameterChoice {
            id: 5,
            feature_id: 1,
            name: "d0".into(),
            unit: "in".into(),
            base_expression: "1 in".into(),
        }]),
        ..names_of(&states())
    }
}

fn texts(draft: &TableDraft, column: &ColumnKey) -> Vec<String> {
    let rows = draft.rows().iter();
    rows.map(|row| draft.cell(&row.ref_, column)).collect()
}

fn names(draft: &TableDraft) -> Vec<&str> {
    draft.rows().iter().map(|row| row.name.as_str()).collect()
}

#[test]
fn a_new_column_has_the_value_of_the_document_until_a_member_has_its_own() {
    let mut draft = TableDraft::new(view());
    draft.add_column(&D0);
    draft.add_column(&EXTRUSION);
    assert_eq!(texts(&draft, &D0), ["1 in"; 3]);
    draft.set_cell(&member(3), &D0, " 2 in ");
    draft.set_cell(&member(1), &EXTRUSION, SUPPRESS);
    assert_eq!(texts(&draft, &D0), ["1 in", "1 in", "2 in"]);
    assert_eq!(texts(&draft, &EXTRUSION), [SUPPRESS, COMPUTE, COMPUTE]);
    draft.remove_column(&D0);
    assert_eq!(draft.columns(), [EXTRUSION]);
    draft.add_column(&D0);
    assert_eq!(texts(&draft, &D0), ["1 in", "1 in", "2 in"]);
}

#[test]
fn an_inserted_row_has_the_values_of_the_row_above_it() {
    let mut draft = TableDraft::new(view());
    draft.set_cell(&member(2), &EXTRUSION, SUPPRESS);
    draft.insert_after(&member(2));
    let expected = ["Primary", "Capture State", "Model State1", "Copy State"];
    assert_eq!(names(&draft), expected);
    assert_eq!(
        texts(&draft, &EXTRUSION),
        [COMPUTE, SUPPRESS, SUPPRESS, COMPUTE]
    );
    let request = draft.request();
    let rows = request.rows.unwrap();
    assert_eq!(rows[2].source.as_deref(), Some(&member(2)));
    assert_eq!(
        (request.expected_generation, rows[2].ref_.member_id),
        (9, 0)
    );
}

#[test]
fn a_copy_of_a_deleted_row_gets_the_values_from_a_row_that_stays() {
    let mut draft = TableDraft::new(view());
    draft.insert_after(&member(2));
    draft.delete_row(&member(2));
    draft.delete_row(&member(1));
    assert_eq!(names(&draft), ["Primary", "Model State1", "Copy State"]);
    assert_eq!(draft.rows()[1].source.as_deref(), Some(&member(1)));
}

#[test]
fn the_first_row_of_a_double_name_stays() {
    let mut draft = TableDraft::new(view());
    draft.rename(&member(3), "Capture State");
    assert_eq!(draft.duplicate_name(), Some("Capture State"));
    draft.delete_duplicates();
    assert_eq!(names(&draft), ["Primary", "Capture State"]);
}

/// The host of the table in these tests: it takes the requests, and refuses the equation "abc". A
/// host without a table tells why.
struct FakeTableHost {
    context: crate::test_context::TestContext,
    window: ModelStateTableUi,
    state: GuiCommandState,
    applied: Vec<SetModelStateTableArgs>,
    table: Option<ModelStateTableView>,
    /// The refusal of the next applied table; empty accepts it.
    refusal: String,
}

impl FakeTableHost {
    fn new(table: Option<ModelStateTableView>) -> Self {
        let mut context = crate::test_context::create();
        context.io_mut().display_size = [1440., 900.];
        context.io_mut().delta_time = 1. / 60.;
        let keys = imgui::ConfigFlags::NAV_ENABLE_KEYBOARD;
        context.io_mut().config_flags.insert(keys);
        context.fonts().build_rgba32_texture();
        let mut host = Self {
            context,
            window: ModelStateTableUi::default(),
            state: GuiCommandState {
                document: Some(7),
                ..Default::default()
            },
            applied: Vec::new(),
            table,
            refusal: String::new(),
        };
        host.window.open(&states());
        host
    }

    fn frame(&mut self, events: &[GuiInputEvent]) -> Vec<GuiAccessibleWidget> {
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        let mut actions = Vec::new();
        let guard = crate::accessibility::begin_frame_capture();
        let ui = self.context.frame();
        self.window.draw(ui, &self.state, &mut actions);
        self.context.render();
        for action in actions {
            self.take(action);
        }
        crate::accessibility::finish_frame_capture(guard, [1.; 2])
    }

    fn take(&mut self, action: GuiShellAction) {
        let GuiShellAction::ModelStateTable {
            document: 7,
            request,
        } = action
        else {
            panic!("expected a request of the table for document 7, got {action:?}");
        };
        match request {
            GuiModelStateTableRequest::Open => self.state.model_state_table = Some(self.shown()),
            GuiModelStateTableRequest::Close => self.state.model_state_table = None,
            GuiModelStateTableRequest::Apply(table) => self.apply(*table),
            GuiModelStateTableRequest::Verify(table) => self.verify(&table),
        }
    }

    fn shown(&self) -> std::sync::Arc<GuiModelStateTable> {
        let is_missing = self.table.is_none();
        let refusal = is_missing.then(|| NO_PART.to_owned());
        std::sync::Arc::new(GuiModelStateTable {
            view: self.table.clone().unwrap_or_default(),
            check: None,
            refusal: refusal.unwrap_or_default(),
        })
    }

    fn apply(&mut self, table: SetModelStateTableArgs) {
        let refusal = std::mem::take(&mut self.refusal);
        if refusal.is_empty() {
            self.applied.push(table);
            self.state.model_state_table = None;
            return;
        }
        let refused = GuiModelStateTable {
            refusal,
            ..(*self.shown()).clone()
        };
        self.state.model_state_table = Some(refused.into());
    }

    fn verify(&mut self, asked: &SetModelStateTableArgs) {
        let mut refused = Vec::new();
        for parameter in asked.parameters.iter().flatten() {
            for cell in parameter.cells.iter().flatten() {
                let expression = cell.expression.as_deref().cloned().unwrap_or_default();
                refused.extend((expression == "abc").then(|| ModelStateTableDiagnostic {
                    row: Some(Box::new(cell.row.clone())),
                    parameter_id: parameter.parameter_id,
                    expression,
                    message: "no parameter has this name".into(),
                }));
            }
        }
        let table = self.state.model_state_table.as_deref().unwrap();
        let check = ModelStateTableVerification {
            valid: refused.is_empty(),
            diagnostics: Some(refused),
        };
        let table = GuiModelStateTable {
            check: Some(check),
            ..table.clone()
        };
        self.state.model_state_table = Some(table.into());
    }

    fn rest(&mut self) -> Vec<GuiAccessibleWidget> {
        self.frame(&[]);
        self.frame(&[]);
        self.frame(&[])
    }

    fn find(&mut self, role: Role, name: &str) -> Option<GuiAccessibleWidget> {
        let widgets = self.rest();
        let is_it = |it: &&GuiAccessibleWidget| it.role == role && it.label == name;
        widgets.iter().rfind(is_it).cloned()
    }

    fn widget(&mut self, role: Role, name: &str) -> GuiAccessibleWidget {
        self.find(role, name).unwrap_or_else(|| {
            let widgets = self.rest();
            let shown: Vec<_> = widgets.iter().map(|it| (it.role, &it.label)).collect();
            panic!("{role:?} {name:?}: expected in the window, got {shown:?}")
        })
    }

    fn press(&mut self, role: Role, name: &str, button: GuiPointerButton, times: usize) {
        let [left, top, right, bottom] = self.widget(role, name).bounds;
        let at = [0.5 * (left + right), 0.5 * (top + bottom)];
        self.frame(&[GuiInputEvent::PointerMoved(at)]);
        for pressed in [true, false].repeat(times) {
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }]);
        }
        // The next click must not be the second half of a double click.
        self.context.io_mut().delta_time = 1.;
        self.frame(&[]);
        self.context.io_mut().delta_time = 1. / 60.;
    }

    fn click(&mut self, role: Role, name: &str) {
        self.press(role, name, GuiPointerButton::Left, 1);
    }

    fn key(&mut self, key: GuiKey) {
        for pressed in [true, false] {
            self.frame(&[GuiInputEvent::Key { key, pressed }]);
        }
    }

    /// Write in a cell as a user does: a double click, the text, and Enter.
    fn write(&mut self, cell: &str, text: &str) {
        self.press(Role::ListItem, cell, GuiPointerButton::Left, 2);
        self.rest();
        let control = |control| {
            GuiInputEvent::Modifiers(GuiModifiers {
                control,
                ..Default::default()
            })
        };
        self.frame(&[control(true)]);
        self.key(GuiKey::A);
        self.frame(&[control(false)]);
        self.key(GuiKey::Backspace);
        self.frame(&[GuiInputEvent::Text(text.into())]);
        self.key(GuiKey::Enter);
    }

    fn add(&mut self, tab: &str, name: &str) {
        self.click(Role::Button, tab);
        self.click(Role::ListItem, name);
        self.click(Role::Button, "Add >>");
    }

    fn value(&mut self, name: &str) -> String {
        let widget = self.widget(Role::ListItem, name);
        widget.value.unwrap_or_default()
    }
}

#[test]
fn a_parameter_of_a_feature_becomes_a_column_and_goes_to_the_host() {
    let mut host = FakeTableHost::new(Some(view()));
    assert!(host.find(Role::TreeItem, "Extrusion1").is_some());
    assert_eq!(host.value("d0"), "1 in");
    host.add("Parameters", "d0");
    assert!(host.find(Role::ListItem, "Chosen: d0").is_some());
    host.write("Copy State d0: 1 in", "2 in");
    assert_eq!(host.value("Copy State d0: 2 in"), "Active member");
    assert_eq!(host.value("Primary d0: 1 in"), "");
    host.click(Role::Button, "OK");
    let table = host.applied.pop().expect("an applied table");
    assert_eq!(table.expected_generation, 9);
    assert_eq!(
        texts(
            &TableDraft::new(ModelStateTableView {
                rows: table.rows,
                parameters: table.parameters,
                ..Default::default()
            }),
            &D0
        ),
        ["1 in", "1 in", "2 in"]
    );
    assert!(!host.window.is_open());
}

#[test]
fn the_cell_of_a_feature_offers_its_two_states() {
    let mut host = FakeTableHost::new(Some(view()));
    host.add("Suppression", "Extrusion1");
    assert!(host.find(Role::ListItem, "Compute").is_none(), "one name");
    host.click(Role::ListItem, "Primary Extrusion1: Compute");
    host.click(Role::ListItem, "Suppress");
    assert!(
        host.find(Role::ListItem, "Primary Extrusion1: Suppress")
            .is_some()
    );
    host.click(Role::Button, "Cancel");
    assert_eq!(host.applied, []);
    assert!(host.state.model_state_table.is_none() && !host.window.is_open());
}

#[test]
fn a_table_that_the_host_refuses_stays_open_with_the_edits_and_the_cause() {
    let mut host = FakeTableHost::new(Some(view()));
    host.add("Parameters", "d0");
    host.write("Copy State d0: 1 in", "2 in");
    host.refusal = "generation 9: expected 10".into();
    host.click(Role::Button, "OK");
    let widgets = host.rest();
    let tells = |it: &GuiAccessibleWidget| it.label.contains("generation 9: expected 10");
    let shown: Vec<_> = widgets.iter().map(|it| (it.role, &it.label)).collect();
    assert!(widgets.iter().any(tells), "{shown:?}");
    assert!(host.window.is_open());
    host.click(Role::Button, "OK");
    assert_eq!(host.applied, [], "the first OK closes the message only");
    assert!(host.find(Role::ListItem, "Copy State d0: 2 in").is_some());
    host.click(Role::Button, "OK");
    assert_eq!(host.applied.len(), 1);
    host.rest();
    assert!(!host.window.is_open());
}

#[test]
fn an_equation_that_the_host_refuses_keeps_the_table_open_with_a_message() {
    let mut host = FakeTableHost::new(Some(view()));
    host.add("Parameters", "d0");
    host.write("Copy State d0: 1 in", "abc");
    assert_eq!(host.value("Copy State d0: abc"), "Unevaluable");
    host.click(Role::Button, "Verify");
    assert!(host.find(Role::Dialog, messages::TITLE).is_none());
    host.click(Role::Button, "OK");
    let widgets = host.rest();
    let tells = |it: &GuiAccessibleWidget| it.label.contains("\"abc\" of d0 in Copy State");
    assert!(widgets.iter().any(tells));
    host.click(Role::Button, "OK");
    assert_eq!(host.value("Copy State d0: abc"), "Unevaluable");
    assert_eq!(host.applied, []);
}

#[test]
fn a_double_name_asks_before_a_row_goes_away() {
    let mut host = FakeTableHost::new(Some(view()));
    host.write("Copy State (Active)", "Capture State");
    assert_eq!(host.value("Capture State"), "Duplicate name");
    host.click(Role::Button, "OK");
    host.click(Role::Button, "No");
    assert!(host.window.is_open() && host.applied.is_empty());
    host.click(Role::Button, "OK");
    host.click(Role::Button, "Yes");
    let rows = host.applied.pop().and_then(|table| table.rows);
    assert_eq!(rows.map(|rows| rows.len()), Some(2));
}

#[test]
fn a_member_without_a_name_can_get_one_or_the_table_closes() {
    let mut host = FakeTableHost::new(Some(view()));
    host.write("Capture State", "");
    assert_eq!(host.value("Unnamed member"), "Empty name");
    host.click(Role::Button, "OK");
    let widgets = host.rest();
    let tells = |it: &GuiAccessibleWidget| it.label.contains("Could not create");
    assert!(widgets.iter().any(tells));
    host.click(Role::Button, "OK");
    assert!(host.window.is_open());
    host.click(Role::Button, "OK");
    host.click(Role::Button, "Cancel");
    assert!(!host.window.is_open());
    assert_eq!(host.applied, []);
}

#[test]
fn the_menu_of_a_row_inserts_a_row_and_escape_closes_the_menu_only() {
    let mut host = FakeTableHost::new(Some(view()));
    host.press(Role::ListItem, "Row 1", GuiPointerButton::Right, 1);
    assert!(!host.widget(Role::ListItem, "Delete Row").enabled);
    assert!(!host.widget(Role::ListItem, "Set As Default Row").enabled);
    host.key(GuiKey::Escape);
    assert!(host.find(Role::ListItem, "Insert Row").is_none());
    assert!(host.window.is_open());
    host.press(Role::ListItem, "Row 2", GuiPointerButton::Right, 1);
    host.click(Role::ListItem, "Insert Row");
    assert_eq!(host.value("Row 3"), "Model State1");
}

#[test]
fn the_menu_of_a_column_removes_it() {
    let mut host = FakeTableHost::new(Some(view()));
    host.add("Parameters", "d0");
    host.press(Role::ListItem, "Column: d0", GuiPointerButton::Right, 1);
    assert!(!host.widget(Role::ListItem, "Material Column").enabled);
    host.click(Role::ListItem, "Delete Column");
    assert!(host.find(Role::ListItem, "Column: d0").is_none());
}

#[test]
fn a_property_of_a_member_goes_to_the_host() {
    let property = ModelStatePropertyKey {
        set: "Summary Information".into(),
        name: "Category".into(),
    };
    let choice = ModelStateTablePropertyChoice {
        property,
        base: None,
    };
    let mut host = FakeTableHost::new(Some(ModelStateTableView {
        available_properties: Some(vec![choice]),
        ..view()
    }));
    host.add("Properties", "Category");
    host.write("Copy State Category:", "Prototype");
    host.click(Role::Button, "OK");
    let columns = host
        .applied
        .pop()
        .and_then(|table| table.properties)
        .unwrap_or_default();
    let cells = columns[0].cells.iter().flatten();
    let own: Vec<_> = cells.filter(|it| it.row == member(3)).collect();
    assert_eq!((columns.len(), own.len()), (1, 1), "{columns:?}");
}

#[test]
fn without_a_table_of_the_host_the_dialog_tells_why_and_does_not_take_a_change() {
    let mut host = FakeTableHost::new(None);
    assert!(host.find(Role::StaticText, NO_TABLE).is_some());
    assert!(host.find(Role::StaticText, NO_PART).is_some());
    for name in ["OK", "Verify"] {
        assert!(!host.widget(Role::Button, name).enabled, "{name}");
    }
    host.press(Role::ListItem, "Row 2", GuiPointerButton::Right, 1);
    assert!(!host.widget(Role::ListItem, "Insert Row").enabled);
    host.key(GuiKey::Escape);
    host.click(Role::Button, "Cancel");
    assert!(!host.window.is_open());
}

#[test]
fn a_host_without_properties_tells_that_they_are_not_available() {
    let mut host = FakeTableHost::new(Some(view()));
    host.click(Role::Button, "Properties");
    assert!(host.find(Role::StaticText, panes::NO_PROPERTIES).is_some());
    assert!(!host.widget(Role::Button, "Add >>").enabled);
}
