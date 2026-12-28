// SPDX-License-Identifier: GPL-2.0-only
//! Place Constraint, Edit Constraint, the warning of the solver, and the relationship rows of the
//! browser over two real boxes (#4433).

use super::{
    assembly_panel_picks_tests::{
        FIRST, Runtime, SECOND, placed, position, runtime_over_two_boxes,
    },
    call_wire,
    part_panel_picks_tests::{click_at, frame},
};
use oblikovati_api::wire::*;
use oblikovati_command_core::OriginItem;
use oblikovati_gui::{
    GuiAnalysisAction, GuiAnalysisChoices, GuiBrowserChoice, GuiConflictAnswer, GuiConstraintDraft,
    GuiConstraintKind, GuiJointKind, GuiRelationshipAction as Action,
    GuiRelationshipChoice as Choice, GuiRelationshipId, GuiRelationshipWindow, GuiShellAction,
};
use serde_json::{Value, json};

const FIRST_ID: GuiRelationshipId = GuiRelationshipId::Constraint(1);

pub(super) fn start(rt: &mut Runtime) {
    rt.start_command("Assembly.Constraint").unwrap();
    frame(rt);
}

pub(super) fn window(rt: &mut Runtime) -> Option<GuiRelationshipWindow> {
    rt.refresh_document_projection();
    rt.build_frame_commands().relationship_window
}

pub(super) fn draft(rt: &mut Runtime) -> GuiConstraintDraft {
    window(rt)
        .and_then(|window| window.draft)
        .expect("an open window")
}

pub(super) fn act(rt: &mut Runtime, action: Action) {
    rt.handle_shell_action(&GuiShellAction::Relationship(action));
}

pub(super) fn change(rt: &mut Runtime, edit: impl Fn(&mut GuiConstraintDraft)) {
    let mut draft = draft(rt);
    edit(&mut draft);
    act(rt, Action::Change(Box::new(draft)));
}

pub(super) fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = rt.workspace().active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

fn on_row(rt: &mut Runtime, choice: Choice) {
    let id = FIRST_ID;
    choose(rt, GuiBrowserChoice::Relationship { id, choice });
}

/// Select an origin item below a component in the browser.
pub(super) fn origin(rt: &mut Runtime, component: usize, item: OriginItem) {
    let path = browser(rt).occurrences[component].path.clone();
    choose(rt, GuiBrowserChoice::OccurrenceOrigin { path, item });
}

pub(super) fn constraints(rt: &mut Runtime) -> Vec<Value> {
    let list = call_wire(rt, METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    list["constraints"].as_array().cloned().unwrap_or_default()
}

fn is_suppressed(rt: &mut Runtime) -> bool {
    // The API leaves out a false.
    constraints(rt)[0]["suppressed"].as_bool().unwrap_or(false)
}

fn browser(rt: &mut Runtime) -> oblikovati_gui::GuiModelBrowser {
    rt.refresh_document_projection();
    rt.build_frame_commands().browser.unwrap()
}

/// Hold the origin planes of the two boxes together with a distance.
fn flush(rt: &mut Runtime, item: OriginItem, offset: &str) {
    start(rt);
    change(rt, |draft| {
        draft.solution = 1;
        draft.value = offset.to_owned();
    });
    origin(rt, 0, item);
    origin(rt, 1, item);
}

fn height(rt: &mut Runtime) -> f64 {
    position(&placed(rt)[1])[2] - position(&placed(rt)[0])[2]
}

fn assert_height(rt: &mut Runtime, expected: f64) {
    let height = height(rt);
    assert!(
        (height - expected).abs() < 1e-6,
        "got {height}, expected {expected}"
    );
}

#[test]
fn a_constraint_takes_the_faces_at_the_cursor_of_two_components() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    assert_eq!(
        rt.status_message(),
        "Select the first geometry to constrain"
    );
    assert!(!window(&mut rt).unwrap().can_accept);
    click_at(&mut rt, FIRST);
    assert_eq!(
        rt.status_message(),
        "Select the second geometry to constrain"
    );
    click_at(&mut rt, SECOND);
    let sides = draft(&mut rt).sides;
    assert_eq!((sides[0][0].component, sides[1][0].component), (1, 2));
    assert_eq!(sides[0][0].label, "Face (Box:1)");
    let open = window(&mut rt).unwrap();
    assert!(open.can_accept, "{}", open.refusal);
    assert!(constraints(&mut rt).is_empty(), "nothing changes before OK");
    act(&mut rt, Action::Accept);
    assert_eq!(window(&mut rt), None);
    let mate = constraints(&mut rt).remove(0);
    assert_eq!(mate["a"]["entity"], json!(sides[0][0].entity));
    let browser = browser(&mut rt);
    assert_eq!(browser.assembly_relationships[0].name, mate["name"]);
    let others = browser
        .occurrences
        .iter()
        .map(|row| row.relationships[0].other_half);
    assert_eq!(others.collect::<Vec<_>>(), [Some(2), Some(1)]);
}

#[test]
fn origin_planes_of_the_browser_hold_an_offset_and_one_undo_takes_it_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    flush(&mut rt, OriginItem::XyPlane, "15 mm");
    assert_height(&mut rt, 0.0);
    act(&mut rt, Action::Accept);
    assert_eq!(constraints(&mut rt)[0]["type"], json!("flush"));
    assert_height(&mut rt, 1.5);
    let rows = browser(&mut rt).assembly_relationships;
    assert_eq!(rows[0].value, "15.000 mm");
    rt.start_command("Edit.Undo").unwrap();
    assert!(constraints(&mut rt).is_empty());
    assert_height(&mut rt, 0.0);
}

#[test]
fn edit_shows_the_saved_inputs_and_changes_the_same_relationship() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    flush(&mut rt, OriginItem::XyPlane, "15 mm");
    act(&mut rt, Action::Accept);
    let name = constraints(&mut rt)[0]["name"].clone();
    on_row(&mut rt, Choice::Edit);
    let open = window(&mut rt).unwrap();
    assert_eq!(open.editing, Some(FIRST_ID));
    let saved = draft(&mut rt);
    assert_eq!((saved.kind, saved.solution), (GuiConstraintKind::Mate, 1));
    assert_eq!(
        (saved.value.as_str(), json!(saved.name)),
        ("15.000 mm", name.clone())
    );
    assert_eq!(saved.sides[1][0].label, "XY Plane (Box:2)");
    change(&mut rt, |draft| draft.value = "30".into());
    let open = window(&mut rt).unwrap();
    assert!(open.can_accept, "{}", open.refusal);
    act(&mut rt, Action::Accept);
    assert_eq!(window(&mut rt), None);
    let rows = constraints(&mut rt);
    assert_eq!((rows.len(), &rows[0]["name"]), (1, &name));
    assert_height(&mut rt, 3.0);
}

#[test]
fn a_wrong_value_is_refused_with_its_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    flush(&mut rt, OriginItem::XyPlane, "no_such_parameter");
    let open = window(&mut rt).unwrap();
    assert!(!open.can_accept);
    assert!(
        open.refusal.contains("no_such_parameter"),
        "{}",
        open.refusal
    );
    change(&mut rt, |draft| draft.value = "30 deg".into());
    let refusal = window(&mut rt).unwrap().refusal;
    assert!(refusal.contains("expected a value in mm"), "{refusal}");
}

#[test]
fn a_conflict_waits_for_the_answer_before_the_assembly_changes() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    flush(&mut rt, OriginItem::XyPlane, "15 mm");
    act(&mut rt, Action::Accept);
    flush(&mut rt, OriginItem::XyPlane, "40 mm");
    act(&mut rt, Action::Accept);
    assert_eq!(window(&mut rt).unwrap().conflict.unwrap().count, 1);
    assert_eq!(constraints(&mut rt).len(), 1);
    act(&mut rt, Action::Answer(GuiConflictAnswer::Edit));
    assert_eq!(window(&mut rt).unwrap().conflict, None);
    act(&mut rt, Action::Accept);
    act(&mut rt, Action::Answer(GuiConflictAnswer::Cancel));
    assert_eq!((window(&mut rt), constraints(&mut rt).len()), (None, 1));
    // After Apply the window stays for the next selections (#4378).
    flush(&mut rt, OriginItem::XyPlane, "40 mm");
    act(&mut rt, Action::Apply);
    act(&mut rt, Action::Answer(GuiConflictAnswer::Cancel));
    let next = draft(&mut rt);
    assert_eq!((next.solution, next.active), (1, 0));
    assert!(next.sides.iter().all(Vec::is_empty) && constraints(&mut rt).len() == 1);
    act(&mut rt, Action::Close);
    flush(&mut rt, OriginItem::XyPlane, "40 mm");
    act(&mut rt, Action::Accept);
    act(&mut rt, Action::Answer(GuiConflictAnswer::Accept));
    assert_eq!(constraints(&mut rt).len(), 2);
    let rows = browser(&mut rt).assembly_relationships;
    assert!(rows.iter().any(|row| !row.healthy), "{rows:?}");
}

#[test]
fn the_menu_suppresses_deletes_and_selects_the_other_half() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    flush(&mut rt, OriginItem::XyPlane, "15 mm");
    act(&mut rt, Action::Accept);
    on_row(&mut rt, Choice::OtherHalf(2));
    assert_eq!(rt.selected_model_items(), ["occurrence/2"]);
    on_row(&mut rt, Choice::Suppress(true));
    assert!(is_suppressed(&mut rt));
    on_row(&mut rt, Choice::Suppress(false));
    assert!(!is_suppressed(&mut rt));
    on_row(&mut rt, Choice::Delete);
    assert!(constraints(&mut rt).is_empty());
}

#[test]
fn an_insert_takes_edges_and_drops_the_faces_of_another_type() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    click_at(&mut rt, FIRST);
    change(&mut rt, |draft| draft.kind = GuiConstraintKind::Insert);
    let changed = draft(&mut rt);
    assert!(changed.sides[0].is_empty() && changed.active == 0);
    click_at(&mut rt, FIRST);
    assert!(draft(&mut rt).sides[0].is_empty(), "a face is no edge");
    click_at(&mut rt, [1.0, 0.0]);
    click_at(&mut rt, [3.0, 2.0]);
    let sides = draft(&mut rt).sides;
    assert!(
        sides[0][0].item.starts_with("occurrence/1/edge:"),
        "{sides:?}"
    );
    assert!(
        sides[1][0].item.starts_with("occurrence/2/edge:"),
        "{sides:?}"
    );
}

/// A third box covers the edge of the first one at y = 0, and it is nearer to the eye.
#[test]
fn a_component_in_front_covers_the_edges_behind_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let above = [
        1., 0., 0., 0., 0., 1., 0., -0.5, 0., 0., 1., 2., 0., 0., 0., 1.,
    ];
    let args = json!({"document": 1, "name": "Box:3", "transform": above});
    call_wire(&mut rt, METHOD_ASSEMBLY_PLACE, args);
    frame(&mut rt);
    start(&mut rt);
    change(&mut rt, |draft| draft.kind = GuiConstraintKind::Insert);
    click_at(&mut rt, [1.0, 0.0]);
    assert!(
        draft(&mut rt).sides[0].is_empty(),
        "the edge is not visible"
    );
    click_at(&mut rt, [1.0, -0.5]);
    let front = draft(&mut rt).sides[0][0].item.clone();
    assert!(front.starts_with("occurrence/3/edge:"), "{front:?}");
}

#[test]
fn escape_closes_the_window_and_keeps_the_assembly() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    flush(&mut rt, OriginItem::XyPlane, "15 mm");
    rt.start_command("Tool.Cancel").unwrap();
    assert_eq!((window(&mut rt), rt.status_message()), (None, "Ready"));
    assert!(constraints(&mut rt).is_empty());
}

pub(super) fn joints(rt: &mut Runtime) -> Vec<Value> {
    let list = call_wire(rt, METHOD_ASSEMBLY_JOINTS_LIST, json!({}));
    list["joints"].as_array().cloned().unwrap_or_default()
}

/// Open Place Joint with the centers of the two boxes; the second box moves.
pub(super) fn center_joint(rt: &mut Runtime) {
    rt.start_command("Assembly.Joint").unwrap();
    origin(rt, 1, OriginItem::CenterPoint);
    origin(rt, 0, OriginItem::CenterPoint);
}

#[test]
fn a_joint_resolves_its_type_and_keeps_its_limits_and_its_position() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    assert_eq!(
        draft(&mut rt).kind,
        GuiConstraintKind::Joint(GuiJointKind::Rigid)
    );
    change(&mut rt, |draft| {
        draft.kind = GuiConstraintKind::Joint(GuiJointKind::Slider);
        draft.value = "2 mm".into();
        draft.joint.linear.end = Some("20 mm".into());
        draft.joint.linear.current = "10 mm".into();
    });
    let open = window(&mut rt).unwrap();
    assert!(open.can_accept, "{}", open.refusal);
    act(&mut rt, Action::Accept);
    let made = joints(&mut rt).remove(0);
    assert_eq!(
        (&made["type"], &made["gap"]),
        (&json!("slider"), &json!(0.2))
    );
    assert_eq!(made["linearPosition"], json!(1.0));
    assert_eq!(made["limits"]["linearMax"], json!(2.0));
    let id = GuiRelationshipId::Joint(1);
    choose(
        &mut rt,
        GuiBrowserChoice::Relationship {
            id,
            choice: Choice::Edit,
        },
    );
    let saved = draft(&mut rt);
    assert_eq!(saved.joint.linear.end.as_deref(), Some("20.000 mm"));
    assert_eq!(saved.joint.linear.current, "10.000 mm");
}

/// OK stored the old origin while the user looked for the new one (#4378).
#[test]
fn ok_waits_for_the_new_origin_of_a_joint() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    assert!(window(&mut rt).unwrap().can_accept);
    change(&mut rt, |draft| draft.active = 0);
    change(&mut rt, |draft| draft.joint.replaces_origin = true);
    assert!(!window(&mut rt).unwrap().can_accept);
    origin(&mut rt, 1, OriginItem::CenterPoint);
    assert!(window(&mut rt).unwrap().can_accept);
}

#[test]
fn a_second_joint_between_two_components_asks_first() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    act(&mut rt, Action::Accept);
    center_joint(&mut rt);
    let question = window(&mut rt).unwrap().question;
    assert!(question.contains("already have a joint"), "{question}");
    act(&mut rt, Action::Confirm(false));
    assert!(draft(&mut rt).sides[1].is_empty());
    origin(&mut rt, 0, OriginItem::CenterPoint);
    act(&mut rt, Action::Confirm(true));
    assert_eq!(draft(&mut rt).sides[1].len(), 1);
}

#[test]
fn the_menu_of_a_joint_locks_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    change(&mut rt, |draft| {
        draft.kind = GuiConstraintKind::Joint(GuiJointKind::Rotational);
    });
    act(&mut rt, Action::Accept);
    let id = GuiRelationshipId::Joint(1);
    choose(
        &mut rt,
        GuiBrowserChoice::Relationship {
            id,
            choice: Choice::Lock(true),
        },
    );
    let guards = browser(&mut rt).assembly_relationships[0].guards.unwrap();
    assert!(guards.locked && !guards.protected);
    // A protection keeps the motions that the lock takes, thus the user must decide.
    let protect = GuiBrowserChoice::Relationship {
        id,
        choice: Choice::Protect(true),
    };
    choose(&mut rt, protect);
    let window = rt.build_frame_commands().relationship_window.unwrap();
    let warning = window.conflict.expect("a warning");
    assert_eq!(warning.undo, Some("Undo this operation"));
    act(&mut rt, Action::Answer(GuiConflictAnswer::Cancel));
    let guards = browser(&mut rt).assembly_relationships[0].guards.unwrap();
    assert!(guards.locked && !guards.protected);
}

#[test]
fn a_ball_joint_has_nothing_to_modify_and_repeats_as_an_automatic_joint() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    center_joint(&mut rt);
    change(&mut rt, |draft| {
        draft.kind = GuiConstraintKind::Joint(GuiJointKind::Ball);
    });
    act(&mut rt, Action::Accept);
    let row = browser(&mut rt).assembly_relationships.remove(0);
    assert!(!row.moves && !row.drives, "{row:?}");
    let choice = Choice::Repeat;
    choose(
        &mut rt,
        GuiBrowserChoice::Relationship { id: row.id, choice },
    );
    let window = rt.build_frame_commands().relationship_window.unwrap();
    let draft = window.draft.expect("the inputs of a new joint");
    let automatic = GuiConstraintKind::Joint(GuiJointKind::Automatic);
    assert_eq!((window.editing, draft.kind), (None, automatic));
}

/// An assembly with two offsets that no position can hold, and with the analysis open.
fn diagnosed() -> Runtime {
    let mut rt = runtime_over_two_boxes();
    for offset in ["15 mm", "40 mm"] {
        flush(&mut rt, OriginItem::XyPlane, offset);
        act(&mut rt, Action::Accept);
    }
    act(&mut rt, Action::Answer(GuiConflictAnswer::Diagnose));
    frame(&mut rt);
    rt
}

fn analyse(rt: &mut Runtime, action: GuiAnalysisAction) {
    rt.handle_shell_action(&GuiShellAction::Analysis(action));
    frame(rt);
}

#[test]
fn the_analysis_shows_the_broken_relationship_below_both_components() {
    let _lease = crate::test_context::acquire();
    let mut rt = diagnosed();
    let shown = rt.build_frame_commands().conflict_analysis.unwrap();
    assert_eq!(shown.components.len(), 2);
    for component in &shown.components {
        let mut broken = component.relationships.iter().map(|(_, broken)| *broken);
        assert!(broken.any(|broken| broken), "{component:?}");
    }
    analyse(&mut rt, GuiAnalysisAction::Close);
    assert_eq!(rt.build_frame_commands().conflict_analysis, None);
    assert_eq!(constraints(&mut rt).len(), 2, "the relationship stays");
    assert!(
        browser(&mut rt)
            .assembly_relationships
            .iter()
            .any(|row| !row.healthy)
    );
}

#[test]
fn the_analysis_removes_the_conflict_in_one_step() {
    let _lease = crate::test_context::acquire();
    for deletes in [false, true] {
        let mut rt = diagnosed();
        let choices = GuiAnalysisChoices {
            deletes,
            only_conflicting: true,
        };
        analyse(&mut rt, GuiAnalysisAction::Change(choices));
        analyse(&mut rt, GuiAnalysisAction::Accept);
        let rows = browser(&mut rt).assembly_relationships;
        assert!(
            rows.iter().all(|row| row.suppressed || row.healthy),
            "{rows:?}"
        );
        assert_eq!(rows.len() < 2, deletes, "{}", rt.status_message());
        rt.start_command("Edit.Undo").expect("undo");
        frame(&mut rt);
        let rows = browser(&mut rt).assembly_relationships;
        assert_eq!(rows.iter().filter(|row| !row.suppressed).count(), 2);
    }
}
