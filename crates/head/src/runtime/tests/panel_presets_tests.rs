// SPDX-License-Identifier: GPL-2.0-only
//! The presets of a feature panel give the panel their values, and stay for the next start of the
//! application (#4401).

use super::{
    extrude_side_tests::{choose_profile, open_on_sketch_with_solid_behind},
    part_panel_picks_tests::{change, frame},
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::declarative::panel_presets::{FirstSettings, PresetAction, PresetRow};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn send(rt: &mut Runtime, event: PropertyPanelEvent) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
    frame(rt);
}

fn preset(rt: &mut Runtime, action: PresetAction) {
    send(rt, PropertyPanelEvent::Preset(action));
}

fn set_distance(rt: &mut Runtime, size: &str) {
    change(rt, "distance", PanelValue::Expression(size.into()));
}

fn distance(rt: &Runtime) -> Option<PanelValue> {
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    tool.commit_values().get("distance").cloned()
}

fn size(text: &str) -> Option<PanelValue> {
    Some(PanelValue::Expression(text.into()))
}

fn row(rt: &Runtime) -> PresetRow {
    rt.frame.panel_presets.row("Create.Extrude")
}

fn started(options: &std::path::Path) -> Runtime {
    let rt = open_on_sketch_with_solid_behind();
    rt.with_prompt_prefs_path(Some(options.to_path_buf()))
        .expect("the options")
}

#[test]
fn a_preset_gives_its_values_back_and_stays_for_the_next_start() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().expect("a folder");
    let options = folder.path().join("options.yaml");
    let mut rt = started(&options);
    set_distance(&mut rt, "8 mm");
    preset(&mut rt, PresetAction::SaveNew);
    preset(&mut rt, PresetAction::Rename("Boss".into()));
    set_distance(&mut rt, "12 mm");
    preset(&mut rt, PresetAction::Select(Some("Boss".into())));
    assert_eq!(distance(&rt), size("8 mm"), "{}", rt.status_message);
    preset(
        &mut rt,
        PresetAction::StartWith(FirstSettings::CurrentPreset),
    );
    // One thread can have only one window at a time.
    drop(rt);
    let mut rt = started(&options);
    assert_eq!(row(&rt).names, ["Boss"]);
    rt.start_command("Create.Extrude").expect("extrude");
    assert_eq!(distance(&rt), size("8 mm"));
    assert_eq!(row(&rt).current.as_deref(), Some("Boss"));
}

#[test]
fn a_new_feature_can_start_with_the_last_used_settings() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_on_sketch_with_solid_behind();
    choose_profile(&mut rt, 1);
    set_distance(&mut rt, "3 mm");
    send(&mut rt, PropertyPanelEvent::Ok);
    let open = rt.workspace().repl().active_tool().is_some();
    assert!(!open, "{}", rt.status_message);
    rt.start_command("Create.Extrude").expect("extrude");
    assert_ne!(
        distance(&rt),
        size("3 mm"),
        "the first default is No Preset"
    );
    preset(&mut rt, PresetAction::StartWith(FirstSettings::LastUsed));
    send(&mut rt, PropertyPanelEvent::Cancel);
    rt.start_command("Create.Extrude").expect("extrude");
    assert_eq!(distance(&rt), size("3 mm"));
    assert_eq!(row(&rt).current, None);
}

#[test]
fn an_action_that_needs_a_preset_tells_its_reason() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_on_sketch_with_solid_behind();
    preset(&mut rt, PresetAction::DeleteCurrent);
    let reason = "expected a selected preset";
    assert!(rt.status_message.contains(reason), "{}", rt.status_message);
}
