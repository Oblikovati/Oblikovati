// SPDX-License-Identifier: GPL-2.0-only
//! Place Joint with clicks on the corners and the edges of two real boxes (#4378).

use super::{
    assembly_panel_picks_tests::{Runtime, placed, position, runtime_over_two_boxes},
    call_wire,
    part_panel_picks_tests::{click_at, frame},
    relationship_window_tests::{change, choose},
};
use oblikovati_api::wire::METHOD_ASSEMBLY_TRANSFORM;
use oblikovati_gui::{
    GuiBrowserChoice, GuiConstraintDraft, GuiRelationshipAction, GuiRelationshipChoice,
    GuiRelationshipId, GuiShellAction,
};
use serde_json::json;

/// The corner of the second box at (2.5, 0), and the corner of the first box at (2, 1). Each click
/// is on the face beside the corner.
const MOVING: [f64; 2] = [2.52, 0.02];
const FIXED: [f64; 2] = [1.98, 0.98];

fn runtime_with_corners() -> Runtime {
    let mut rt = runtime_over_two_boxes();
    rt.start_command("Assembly.Joint").unwrap();
    frame(&mut rt);
    click_at(&mut rt, MOVING);
    click_at(&mut rt, FIXED);
    rt
}

fn draft(rt: &mut Runtime) -> GuiConstraintDraft {
    rt.refresh_document_projection();
    let window = rt.build_frame_commands().relationship_window;
    window.and_then(|window| window.draft).expect("Place Joint")
}

fn accept(rt: &mut Runtime) {
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Accept));
    assert_eq!(rt.status_message(), "Ready");
}

fn near(actual: [f64; 3], expected: [f64; 3]) {
    let is_near = (0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1e-6);
    assert!(is_near, "{actual:?}, expected {expected:?}");
}

#[test]
fn a_joint_connects_the_clicked_corners() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_corners();
    let labels = draft(&mut rt).sides.map(|side| {
        let side = side.into_iter().next();
        side.map(|side| side.label).unwrap_or_default()
    });
    assert_eq!(labels, ["Corner (Box:2)", "Corner (Box:1)", ""]);
    accept(&mut rt);
    near(position(&placed(&mut rt)[1]), [2.0, 0.0, 0.0]);
}

#[test]
fn invert_align_turns_the_component_and_an_edit_shows_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_corners();
    change(&mut rt, |draft| draft.joint.inverted = true);
    accept(&mut rt);
    near(position(&placed(&mut rt)[1]), [2.0, 2.0, 0.0]);
    let choice = GuiBrowserChoice::Relationship {
        id: GuiRelationshipId::Joint(1),
        choice: GuiRelationshipChoice::Edit,
    };
    choose(&mut rt, choice);
    let saved = draft(&mut rt);
    assert!(saved.joint.inverted);
    assert_eq!(saved.sides[0][0].label, "Corner (Box:2)");
    accept(&mut rt);
    near(position(&placed(&mut rt)[1]), [2.0, 2.0, 0.0]);
}

#[test]
fn an_align_button_takes_an_edge_of_its_own_component_only() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_corners();
    change(&mut rt, |draft| draft.joint.aligning = Some(0));
    // The lower edge of the first box, which is not the component of the first origin.
    click_at(&mut rt, [1.0, 0.0]);
    assert!(
        rt.status_message().contains("Align 1"),
        "{}",
        rt.status_message()
    );
    assert_eq!(draft(&mut rt).joint.alignment, [None, None]);
    click_at(&mut rt, [3.0, 0.0]);
    let aligned = draft(&mut rt).joint;
    assert_eq!(aligned.aligning, None);
    assert_eq!(aligned.alignment[0].as_ref().unwrap().label, "Edge (Box:2)");
    accept(&mut rt);
    let turned = placed(&mut rt)[1]["transform"][0].as_f64().unwrap();
    assert!(
        turned.abs() < 1e-6,
        "expected a quarter turn, got cosine {turned}"
    );
}

/// The highest and the lowest screen row of the preview, which has its own color.
fn preview_rows(rt: &mut Runtime) -> Option<[i32; 2]> {
    let commands = rt.build_frame_commands();
    let lines = commands.gizmo_lines.iter();
    let own = lines.filter(|(_, color, _)| *color == [0.95, 0.65, 0.15, 1.0]);
    let rows = own.flat_map(|(points, ..)| points.iter().map(|point| point[1]));
    rows.fold(None, |ends, row| match ends {
        None => Some([row, row]),
        Some([low, high]) => Some([low.min(row), high.max(row)]),
    })
}

#[test]
fn a_complete_joint_plays_until_the_component_is_at_its_connected_place() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_corners();
    change(&mut rt, |draft| draft.joint.inverted = true);
    let connected = preview_rows(&mut rt);
    rt.handle_shell_action(&GuiShellAction::Relationship(
        GuiRelationshipAction::Animate,
    ));
    let mut seen = Vec::new();
    for _ in 0..60 {
        frame(&mut rt);
        seen.push(preview_rows(&mut rt));
    }
    assert!(seen.iter().any(|rows| *rows != connected), "no motion");
    assert_eq!(seen.last(), Some(&connected));
    assert_eq!(
        placed(&mut rt)[1]["transform"][3],
        3.5,
        "no change is stored"
    );
}

#[test]
fn automatic_playing_stays_cleared_in_the_next_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_corners();
    change(&mut rt, |draft| draft.joint.plays_by_hand = true);
    rt.handle_shell_action(&GuiShellAction::Relationship(GuiRelationshipAction::Close));
    rt.start_command("Assembly.Joint").unwrap();
    assert!(draft(&mut rt).joint.plays_by_hand);
}

/// The first component hides the second one, which has the same place (#4378).
#[test]
fn the_second_origin_is_on_the_other_component_at_the_same_place() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let flat = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let args = json!({"id": 2, "transform": flat});
    let _ = call_wire(&mut rt, METHOD_ASSEMBLY_TRANSFORM, args);
    rt.start_command("Assembly.Joint").unwrap();
    frame(&mut rt);
    click_at(&mut rt, [1.98, 0.98]);
    click_at(&mut rt, [0.02, 0.02]);
    let sides = draft(&mut rt).sides;
    let components: Vec<u64> = sides.iter().flatten().map(|side| side.component).collect();
    assert_eq!(components.len(), 2, "{sides:?}");
    assert_ne!(components[0], components[1], "{sides:?}");
}
