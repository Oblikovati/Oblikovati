// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::{
    shell_actions::scene_delete::tests::{Runtime, box_and_line},
    tests::{call_wire, part_panel_picks_tests::frame},
};
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_MODEL_SELECT};

/// A line and its two instances, 1 cm and 2 cm above it.
fn line_with_two_instances() -> Runtime {
    let mut rt = box_and_line();
    let bodies = rt.listed_bodies().unwrap();
    let line = bodies.iter().find(|body| body.faces == 0).unwrap();
    for height in ["10 mm", "20 mm"] {
        let args = json!({
            "source": {"referenceKey": line.key}, "geometry": "instance",
            "translation": ["0 mm", "0 mm", height]
        });
        let request = json!({"kind": "duplicateObject", "args": args});
        call_wire(&mut rt, METHOD_FEATURES_ADD, request);
    }
    frame(&mut rt);
    rt
}

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

#[test]
fn only_the_picked_instance_becomes_independent() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_with_two_instances();
    let [first, second] = rt.instances().unwrap()[..] else {
        panic!("expected two instances");
    };
    let mut bodies = rt.listed_bodies().unwrap().into_iter();
    let picked = bodies.find(|body| body.feature_id == first).unwrap().key;
    let select = json!({"refs": [picked], "mode": "replace"});
    call_wire(&mut rt, METHOD_MODEL_SELECT, select);
    frame(&mut rt);
    run(&mut rt, COMMAND);
    assert_eq!(rt.instances().unwrap(), [second]);
    assert_eq!(rt.status_message(), "1 instances expanded");
    run(&mut rt, "edit.undo");
    assert_eq!(rt.instances().unwrap(), [first, second]);
}

#[test]
fn without_a_pick_the_command_asks_about_all_instances() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_with_two_instances();
    run(&mut rt, COMMAND);
    let notice = rt.frame.sheet_notice.clone().unwrap();
    assert_eq!(notice.title, EXPAND_INSTANCES_TITLE);
    assert_eq!(rt.instances().unwrap().len(), 2);
    assert!(rt.accept_sheet_notice());
    assert_eq!(rt.instances().unwrap(), Vec::<u64>::new());
    run(&mut rt, COMMAND);
    assert_eq!(rt.status_message(), NONE);
}
