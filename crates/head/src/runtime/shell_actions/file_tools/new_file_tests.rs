// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, runtime_over_box};
use oblikovati_command_core::PanelValue;

fn body_count<F: DocumentFiles>(rt: &mut DesktopRuntime<F>) -> usize {
    rt.listed_bodies().map_or(0, |bodies| bodies.len())
}

#[test]
fn a_missing_template_gives_a_blank_part_beside_the_old_one_and_a_warning() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(body_count(&mut rt) > 0);
    rt.start_command(COMMAND).unwrap();
    change(&mut rt, FILE, PanelValue::Text("/none/wire.opd".into()));
    assert!(rt.commit_file_panel() && !rt.file_panel_is_open());
    assert!(rt.status_message().contains("Warning: Template Wire File"));
    assert_eq!(
        (rt.workspace.documents().len(), body_count(&mut rt)),
        (2, 0)
    );
}

#[test]
fn the_new_part_has_the_bodies_of_the_template_only_while_the_check_box_is_on() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let id = rt.workspace.active_document_id().unwrap();
    let (version, guids) = (&rt.version, &mut rt.guids);
    let saved = rt
        .workspace
        .save_document_as(id, "/wires/box.opd".as_ref(), version, guids);
    saved.unwrap();
    for (is_on, bodies) in [(true, 1), (false, 0)] {
        rt.start_command(COMMAND).unwrap();
        change(&mut rt, LOAD, PanelValue::Toggle(is_on));
        change(&mut rt, FILE, PanelValue::Text("/wires/box.opd".into()));
        assert!(rt.commit_file_panel(), "{}", rt.status_message());
        assert_eq!(body_count(&mut rt), bodies, "{}", rt.status_message());
    }
}

#[test]
fn the_next_session_has_the_answers_of_the_last_one() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    let mut first = runtime_over_box();
    first.frame.prompt_prefs_path = Some(options.clone());
    first.start_command(COMMAND).unwrap();
    change(&mut first, LOAD, PanelValue::Toggle(false));
    change(&mut first, FILE, PanelValue::Text("/wires/a.opd".into()));
    assert!(first.commit_file_panel());
    // The GUI permits one runtime at a time.
    drop(first);
    let mut second = runtime_over_box();
    second.frame.prompt_prefs_path = Some(options);
    let read = NewFileOptions::of(&second.new_file_panel().unwrap()).unwrap();
    let wanted = NewFileOptions {
        load_template: false,
        template: "/wires/a.opd".into(),
    };
    assert_eq!(read, wanted);
}
