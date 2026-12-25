// SPDX-License-Identifier: GPL-2.0-only
//! The user patterns a component, edits the pattern, and changes one element (#4433).

use super::{
    assembly_panel_picks_tests::{Runtime, runtime_over_two_boxes},
    author_extruded_part, call_wire,
    part_panel_picks_tests::{click_at, frame},
};
use oblikovati_api::wire::{
    METHOD_ASSEMBLY_PLACE, METHOD_DOCUMENTS_ACTIVATE, METHOD_FEATURES_ADD,
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_command_core::OriginItem;
use oblikovati_gui::{
    GuiBrowserChoice, GuiComponentPattern, GuiOccurrencePath, GuiPatternAction, GuiPatternChoice,
    GuiPatternDraft, GuiPatternMode, GuiPatternPick, GuiPatternWindow, GuiShellAction,
};
use serde_json::json;

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = rt.workspace().active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    frame(rt);
}

fn window(rt: &mut Runtime) -> GuiPatternWindow {
    let window = rt.build_frame_commands().pattern_window;
    window.unwrap_or_else(|| panic!("no window: {}", rt.status_message()))
}

fn change(rt: &mut Runtime, edit: impl FnOnce(&mut GuiPatternDraft)) {
    let mut draft = window(rt).draft;
    edit(&mut draft);
    ask(rt, GuiPatternAction::Change(Box::new(draft)));
}

fn ask(rt: &mut Runtime, action: GuiPatternAction) {
    rt.handle_shell_action(&GuiShellAction::Pattern(action));
    frame(rt);
}

fn pick(rt: &mut Runtime, pick: GuiPatternPick, item: OriginItem) {
    change(rt, |draft| draft.active = Some(pick));
    choose(rt, GuiBrowserChoice::Origin(item));
}

fn pattern(rt: &mut Runtime) -> GuiComponentPattern {
    let browser = rt.build_frame_commands().browser.expect("a browser");
    let mut patterns = browser.component_patterns;
    assert_eq!(patterns.len(), 1, "{}", rt.status_message());
    patterns.remove(0)
}

fn components(rt: &mut Runtime) -> usize {
    let browser = rt.build_frame_commands().browser.expect("a browser");
    browser.occurrences.len()
}

/// The window with the second box as its component.
fn opened(mode: GuiPatternMode) -> Runtime {
    let mut rt = runtime_over_two_boxes();
    rt.start_command("Assembly.Pattern").expect("the window");
    frame(&mut rt);
    let browser = rt.build_frame_commands().browser.expect("a browser");
    let path = browser.occurrences[1].path.clone();
    choose(&mut rt, GuiBrowserChoice::Occurrence(path));
    assert_eq!(window(&mut rt).component, "Box:2");
    change(&mut rt, |draft| draft.mode = mode);
    rt
}

fn with_row_of(columns: &str) -> Runtime {
    let mut rt = opened(GuiPatternMode::Rectangular);
    pick(&mut rt, GuiPatternPick::Column, OriginItem::XAxis);
    change(&mut rt, |draft| draft.counts[0] = columns.into());
    ask(&mut rt, GuiPatternAction::Accept);
    rt
}

fn paths(rt: &mut Runtime) -> Vec<GuiOccurrencePath> {
    let browser = rt.build_frame_commands().browser.expect("a browser");
    let rows = browser.occurrences.iter();
    rows.map(|row| row.path.clone()).collect()
}

/// The second click must not go to the selection of the browser.
#[test]
fn a_click_on_another_component_replaces_the_preselected_one() {
    let mut rt = runtime_over_two_boxes();
    let paths = paths(&mut rt);
    choose(&mut rt, GuiBrowserChoice::Occurrence(paths[0].clone()));
    rt.start_command("Assembly.Pattern").expect("the window");
    frame(&mut rt);
    assert_eq!(window(&mut rt).component, "Box:1");
    choose(&mut rt, GuiBrowserChoice::Occurrence(paths[1].clone()));
    assert_eq!(window(&mut rt).component, "Box:2");
}

#[test]
fn each_click_adds_a_component_or_removes_a_selected_one() {
    let mut rt = opened(GuiPatternMode::Rectangular);
    let paths = paths(&mut rt);
    let first = || GuiBrowserChoice::Occurrence(paths[0].clone());
    choose(&mut rt, first());
    assert_eq!(window(&mut rt).component, "Box:2, Box:1");
    choose(&mut rt, first());
    assert_eq!(window(&mut rt).component, "Box:2");
    choose(&mut rt, first());
    pick(&mut rt, GuiPatternPick::Column, OriginItem::XAxis);
    ask(&mut rt, GuiPatternAction::Accept);
    let made = pattern(&mut rt);
    let places = made.elements.iter().map(|it| it.occurrences.clone());
    assert_eq!(places.collect::<Vec<_>>(), [vec![1, 0], vec![2, 3]]);
    let (id, choice) = (made.id, GuiPatternChoice::Edit);
    choose(&mut rt, GuiBrowserChoice::ComponentPattern { id, choice });
    assert_eq!(window(&mut rt).component, "Box:2, Box:1");
}

#[test]
fn a_rectangular_pattern_needs_a_column_direction_only() {
    let mut rt = opened(GuiPatternMode::Rectangular);
    assert!(!window(&mut rt).can_accept);
    pick(&mut rt, GuiPatternPick::Column, OriginItem::XAxis);
    let shown = window(&mut rt);
    assert_eq!(shown.directions, ["X Axis", "", ""]);
    assert!(shown.can_accept, "{}", shown.refusal);
    assert!(
        !rt.build_frame_commands().gizmo_lines.is_empty(),
        "an arrow"
    );
    ask(&mut rt, GuiPatternAction::Accept);
    assert!(rt.build_frame_commands().pattern_window.is_none());
    assert_eq!(rt.status_message(), "Ready");
    let made = pattern(&mut rt);
    assert_eq!(made.name, "Component Pattern 1:1");
    let places = made.elements.iter().map(|it| it.occurrences.clone());
    assert_eq!(places.collect::<Vec<_>>(), [vec![1], vec![2]]);
}

#[test]
fn an_edit_opens_with_the_saved_inputs_and_adds_rows() {
    let mut rt = with_row_of("3");
    let id = pattern(&mut rt).id;
    let choice = GuiPatternChoice::Edit;
    choose(&mut rt, GuiBrowserChoice::ComponentPattern { id, choice });
    let shown = window(&mut rt);
    assert!(shown.is_edit);
    assert_eq!(shown.directions, ["X Axis", "", ""]);
    assert_eq!(shown.draft.counts[..2], ["3", "1"]);
    assert_eq!(shown.draft.spacings[0], "2.000 mm");
    pick(&mut rt, GuiPatternPick::Row, OriginItem::YAxis);
    change(&mut rt, |draft| draft.counts[1] = "2".into());
    change(&mut rt, |draft| draft.spacings[1] = "4 mm".into());
    ask(&mut rt, GuiPatternAction::Accept);
    assert_eq!(
        pattern(&mut rt).elements.len(),
        6,
        "{}",
        rt.status_message()
    );
    assert_eq!(components(&mut rt), 7);
}

#[test]
fn a_wrong_count_is_refused_and_cancel_changes_nothing() {
    let mut rt = opened(GuiPatternMode::Rectangular);
    pick(&mut rt, GuiPatternPick::Column, OriginItem::XAxis);
    for wrong in ["0", "2.5", "many"] {
        change(&mut rt, |draft| draft.counts[0] = wrong.into());
        let shown = window(&mut rt);
        assert!(!shown.can_accept);
        assert!(shown.refusal.contains(wrong), "{}", shown.refusal);
    }
    ask(&mut rt, GuiPatternAction::Close);
    assert_eq!(components(&mut rt), 2);
}

#[test]
fn a_circular_pattern_with_a_fixed_orientation_needs_a_radius_point() {
    let mut rt = opened(GuiPatternMode::Circular);
    pick(&mut rt, GuiPatternPick::Axis, OriginItem::ZAxis);
    assert!(window(&mut rt).can_accept);
    change(&mut rt, |draft| draft.keeps_orientation = true);
    assert!(!window(&mut rt).can_accept);
    change(&mut rt, |draft| {
        draft.active = Some(GuiPatternPick::RadiusPoint);
    });
    assert_eq!(rt.status_message(), "Define Radius Point");
    choose(&mut rt, GuiBrowserChoice::Origin(OriginItem::CenterPoint));
    let shown = window(&mut rt);
    assert_eq!(shown.radius_point, "Center Point");
    assert!(shown.can_accept, "{}", shown.refusal);
    ask(&mut rt, GuiPatternAction::Accept);
    assert_eq!(pattern(&mut rt).elements.len(), 4);
}

#[test]
fn an_element_can_be_suppressed_or_independent() {
    let mut rt = with_row_of("2");
    let id = pattern(&mut rt).id;
    let element = |rt: &mut Runtime, choice: GuiPatternChoice| {
        choose(rt, GuiBrowserChoice::ComponentPattern { id, choice });
        pattern(rt).elements.remove(1)
    };
    assert!(element(&mut rt, GuiPatternChoice::Suppress(1, true)).suppressed);
    assert!(!element(&mut rt, GuiPatternChoice::Suppress(1, false)).suppressed);
    assert!(element(&mut rt, GuiPatternChoice::Independent(1, true)).independent);
}

#[test]
fn an_item_without_a_part_pattern_is_refused_by_name() {
    let mut rt = opened(GuiPatternMode::Associative);
    change(&mut rt, |draft| {
        draft.active = Some(GuiPatternPick::PartPattern);
    });
    choose(&mut rt, GuiBrowserChoice::Origin(OriginItem::XAxis));
    let told = rt.status_message();
    assert!(told.contains("Feature Pattern Select"), "{told}");
    assert!(!window(&mut rt).can_accept);
}

/// A part with two studs in a pattern, below the two boxes; the second stud is at `STUD`.
fn place_studs(rt: &mut Runtime) {
    let assembly = rt.workspace().active_document_id().unwrap().raw();
    author_extruded_part(rt, "Plate", "5 mm");
    let part = rt.workspace().active_document_id().unwrap().raw();
    let sketch = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"].clone();
    let square = json!({
        "sketchIndex": sketch, "kind": "rectangle", "points": [[0.2, 0.2], [0.4, 0.4]],
    });
    call_wire(rt, METHOD_SKETCH_ADD_ENTITY, square);
    let args = json!({"sketchIndex": sketch, "distance": "10 mm", "operation": "join"});
    let stud = json!({"kind": "extrude", "args": args});
    let stud = call_wire(rt, METHOD_FEATURES_ADD, stud)["name"].clone();
    let args = json!({"sourceFeatures": [stud], "countX": 2, "countY": 1, "stepX": [0.8, 0, 0]});
    let pattern = json!({"kind": "patternRectangular", "args": args});
    call_wire(rt, METHOD_FEATURES_ADD, pattern);
    call_wire(rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": assembly}));
    let below = [
        1., 0., 0., 0., 0., 1., 0., -2., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let place = json!({"document": part, "name": "Plate:1", "transform": below});
    call_wire(rt, METHOD_ASSEMBLY_PLACE, place);
    frame(rt);
}

const STUD: [f64; 2] = [1.1, -1.7];

#[test]
fn a_click_on_a_stud_makes_the_component_follow_the_studs() {
    let mut rt = opened(GuiPatternMode::Associative);
    ask(&mut rt, GuiPatternAction::Close);
    place_studs(&mut rt);
    rt.start_command("Assembly.Pattern").expect("the window");
    frame(&mut rt);
    let paths = paths(&mut rt);
    choose(&mut rt, GuiBrowserChoice::Occurrence(paths[1].clone()));
    change(&mut rt, |draft| {
        draft.active = Some(GuiPatternPick::PartPattern);
    });
    click_at(&mut rt, STUD);
    let shown = window(&mut rt);
    assert!(!shown.followed.is_empty(), "{}", rt.status_message());
    assert!(shown.can_accept, "{}", shown.refusal);
    ask(&mut rt, GuiPatternAction::Accept);
    let made = pattern(&mut rt);
    assert_eq!((made.elements.len(), made.lost.as_str()), (2, ""));
    let (id, choice) = (made.id, GuiPatternChoice::Edit);
    choose(&mut rt, GuiBrowserChoice::ComponentPattern { id, choice });
    let edited = window(&mut rt);
    assert_eq!(edited.draft.mode, GuiPatternMode::Associative);
    assert_eq!(edited.followed, shown.followed);
}
