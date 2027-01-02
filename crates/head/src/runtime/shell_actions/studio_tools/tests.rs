// SPDX-License-Identifier: GPL-2.0-only
//! The tools for the picture of the view on the live runtime (#4405).
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, runtime_over_box};
use oblikovati_api::types::{
    SHADED_WITH_EDGES_RENDERING, WIREFRAME_NO_HIDDEN_EDGES, WIREFRAME_RENDERING,
};
use oblikovati_gui::{DELETE_LIGHTS_TITLE, GuiBrowserChoice, notice_command};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command)
        .unwrap_or_else(|e| panic!("{command}: {e}"));
}

fn press(rt: &mut Runtime, button: &str) {
    change(rt, button, PanelValue::Toggle(true));
}

fn type_in(rt: &mut Runtime, field: &str, text: &str) {
    change(rt, field, PanelValue::Text(text.into()));
}

fn controls(rt: &Runtime) -> Vec<PanelControlSpec> {
    let panel = rt.shell.property_panel().active_spec().expect("a panel");
    panel.sections[0].controls.clone()
}

fn text_in(rt: &Runtime, field: &str) -> String {
    let found = controls(rt).into_iter().find(|it| it.id() == field);
    match found {
        Some(PanelControlSpec::TextInput { value, .. }) => value,
        Some(PanelControlSpec::EnumChoice { selected, .. }) => selected,
        other => panic!("{field}: expected a field with a value, got {other:?}"),
    }
}

#[test]
fn hidden_line_goes_back_to_the_mode_before_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for before in [WIREFRAME_RENDERING, SHADED_WITH_EDGES_RENDERING] {
        rt.workspace.set_display_mode(before);
        run(&mut rt, hidden_line::COMMAND);
        assert_eq!(rt.workspace.display_mode(), WIREFRAME_NO_HIDDEN_EDGES);
        run(&mut rt, hidden_line::COMMAND);
        assert_eq!(rt.workspace.display_mode(), before);
    }
}

#[test]
fn the_focal_length_and_the_angle_of_view_follow_each_other() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.workspace.camera_mut().orthographic = false;
    run(&mut rt, camera_editor::COMMAND);
    type_in(&mut rt, "Focal Length", "50");
    assert_eq!(text_in(&rt, "Angle of View"), "39.60 deg");
    assert_eq!(text_in(&rt, "Focal Length"), "50", "the typed text stays");
    type_in(&mut rt, "Angle of View", "90 deg");
    assert_eq!(text_in(&rt, "Focal Length"), "18.00 mm");
    // The film is 36 mm wide and 24 mm high.
    let wanted = 2.0 * (24.0_f64 / 36.0).atan().to_degrees();
    assert!((rt.workspace.camera().fov_degrees - wanted).abs() < 1e-9);
    type_in(&mut rt, "Angle of View", "wide");
    assert!(rt.commit_studio_panel() && rt.studio_panel_is_open());
    assert!(rt.status_message().contains("expected a number"));
    type_in(&mut rt, "Angle of View", "90");
    assert!(rt.commit_studio_panel() && !rt.studio_panel_is_open());
    rt.workspace.camera_mut().orthographic = true;
    assert!(rt.start_command(camera_editor::COMMAND).is_err());
}

#[test]
fn new_lights_are_listed_and_a_question_comes_before_their_end() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(rt.start_command(light_list::DELETE_ALL).is_err());
    run(&mut rt, light_list::COMMAND);
    press(&mut rt, "New Spot Light");
    press(&mut rt, "New Spot Light");
    let rows: Vec<_> = controls(&rt)
        .into_iter()
        .filter_map(|it| match it {
            PanelControlSpec::Toggle { label, checked, .. } => Some((label, checked)),
            _ => None,
        })
        .collect();
    let row = |name: &str, checked| (name.to_owned(), checked);
    let wanted = [
        row("Default Light", false),
        row("Spot Light", false),
        row("Spot Light 2", true),
    ];
    assert_eq!(rows, wanted);
    assert_eq!(rt.view_look().lights.lights.len(), 3);
    run(&mut rt, light_list::DELETE_ALL);
    assert_eq!(rt.workspace.lights().len(), 3, "the question comes first");
    run(&mut rt, notice_command(DELETE_LIGHTS_TITLE).unwrap());
    assert_eq!(rt.workspace.lights().len(), 1);
    assert!(rt.status_message().contains("Default Light"));
}

#[test]
fn the_light_source_limits_the_lights_of_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    run(&mut rt, light_list::COMMAND);
    press(&mut rt, "New Point Light");
    press(&mut rt, "New Directional Light");
    for (source, count) in [
        ("Selected Lights", 1),
        ("Default Light", 1),
        ("All Lights", 3),
    ] {
        run(&mut rt, light_source::COMMAND);
        change(&mut rt, "Light Source", PanelValue::Choice(source.into()));
        assert_eq!(rt.view_look().lights.lights.len(), count, "{source}");
    }
    let default_look = {
        rt.frame.studio_tools.source = light_source::LightSource::Default;
        rt.view_look()
    };
    rt.frame.studio_tools.source = light_source::LightSource::Selected;
    assert_ne!(rt.view_look(), default_look);
    rt.frame.studio_tools.selected_lights.clear();
    assert_eq!(rt.view_look(), default_look, "no selected light");
}

#[test]
fn the_editor_has_only_the_common_fields_of_different_lights() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(rt.start_command(light_editor::COMMAND).is_err());
    run(&mut rt, light_list::COMMAND);
    press(&mut rt, "New Spot Light");
    run(&mut rt, light_editor::COMMAND);
    type_in(&mut rt, "Spread Angle", "60");
    type_in(&mut rt, "Intensity", "2.5");
    assert!(rt.commit_studio_panel(), "{}", rt.status_message());
    let spot = rt.workspace.lights()[1].clone();
    assert_eq!(spot.intensity, 2.5);
    assert!((spot.spot_outer_angle.to_degrees() - 30.0).abs() < 1e-5);
    run(&mut rt, light_list::COMMAND);
    press(&mut rt, "New Point Light");
    press(&mut rt, "Select All");
    run(&mut rt, light_editor::COMMAND);
    assert_eq!(text_in(&rt, "Light Type"), "—");
    assert_eq!(text_in(&rt, "Intensity"), "—");
    assert!(controls(&rt).iter().all(|it| it.id() != "Spread Angle"));
    let before = rt.workspace.lights().to_vec();
    assert!(rt.commit_studio_panel(), "{}", rt.status_message());
    assert_eq!(rt.workspace.lights(), before, "mixed values change nothing");
}

#[test]
fn a_new_camera_takes_the_lowest_free_number_and_keeps_its_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let rows = |rt: &Runtime| rt.build_frame_commands().browser.unwrap().cameras;
    for _ in 0..3 {
        run(&mut rt, new_camera::COMMAND);
    }
    let delete = GuiBrowserChoice::DeleteCamera("Camera#2".into());
    rt.camera_choice(&delete).unwrap().unwrap();
    assert_eq!(rows(&rt), ["Camera#1", "Camera#3"]);
    run(&mut rt, new_camera::COMMAND);
    assert_eq!(rt.status_message(), "New camera (Camera#2) was created");
    let kept = rt.workspace.camera().eye;
    rt.workspace.camera_mut().eye = [1.0, 2.0, 33.0];
    let show = GuiBrowserChoice::ShowCamera("Camera#2".into());
    rt.camera_choice(&show).unwrap().unwrap();
    assert_eq!(rt.workspace.camera().eye, kept);
}
