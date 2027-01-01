// SPDX-License-Identifier: GPL-2.0-only
//! The tools for shaders and for diagnostic colors on the live runtime (#4405).
use super::*;
use crate::runtime::{
    shell_actions::{
        WireRequest,
        studio_tools::{apply_shaders, diagnostic_color, shader_library, shader_list},
    },
    tests::part_panel_picks_tests::{change, frame, pixel_at, runtime_over_box},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_viewport::DiagnosticShaderMode;
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const ON_BOX: [f64; 2] = [0.6, 0.5];

fn open(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
}

fn press(rt: &mut Runtime, field: &str) {
    change(rt, field, PanelValue::Toggle(true));
}

fn click(rt: &mut Runtime, at: [f64; 2]) -> Result<(), String> {
    frame(rt);
    let pixel = pixel_at(rt, at);
    rt.use_shader_tool_at(pixel)
}

fn box_shader(rt: &mut Runtime) -> Option<String> {
    let key = rt.listed_bodies().unwrap()[0].key.clone();
    rt.workspace.body_appearance_ids(&key)[0].map(str::to_owned)
}

fn undo(rt: &mut Runtime) {
    let id = rt.workspace.active_document_id().unwrap();
    rt.workspace.undo(id).unwrap();
}

fn mode(rt: &Runtime) -> Option<DiagnosticShaderMode> {
    rt.surface_shader().map(|it| it.mode)
}

#[test]
fn a_visual_state_brings_its_colors_back_and_undo_forgets_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    open(&mut rt, COMMAND);
    press(&mut rt, "Zebra");
    press(&mut rt, "Store Visual State 1");
    press(&mut rt, "Clay");
    assert_eq!(mode(&rt), Some(DiagnosticShaderMode::ClayAo));
    press(&mut rt, "Store Visual State 2");
    undo(&mut rt);
    let [_, (_, second), _] = STATES;
    assert!(rt.visual_state(second).unwrap().is_none());
    press(&mut rt, "Store Visual State 2");
    press(&mut rt, "Visual State 1");
    assert_eq!(mode(&rt), Some(DiagnosticShaderMode::Zebra));
    press(&mut rt, "Visual State 2");
    assert_eq!(mode(&rt), Some(DiagnosticShaderMode::ClayAo));
    open(&mut rt, "Inspect.Zebra");
    assert_eq!(mode(&rt), Some(DiagnosticShaderMode::Zebra));
    open(&mut rt, COMMAND);
    press(&mut rt, "Shading Off");
    assert_eq!(mode(&rt), None);
}

#[test]
fn a_click_gives_the_active_shader_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let red = rt.workspace.create_colored_appearance("Red", [255, 0, 0]);
    let red = red.unwrap();
    open(&mut rt, apply_shaders::COMMAND);
    assert!(rt.shader_tool_runs());
    let cause = click(&mut rt, ON_BOX).unwrap_err();
    assert!(cause.contains("select a shader"), "{cause}");
    press(&mut rt, &format!("shader/{red}"));
    click(&mut rt, ON_BOX).unwrap();
    assert_eq!(box_shader(&mut rt), Some(red));
    undo(&mut rt);
    assert_eq!(box_shader(&mut rt), None);
}

/// The API puts a new appearance into the project library (#4405).
#[test]
fn a_shader_of_the_project_library_is_in_the_panel() {
    use oblikovati_api::wire::{CreateAppearanceArgs, METHOD_APPEARANCES_CREATE};
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let paint = CreateAppearanceArgs {
        base_id: "default".into(),
        name: "Shop Paint".into(),
    };
    let paint = WireRequest::new(METHOD_APPEARANCES_CREATE, &paint).unwrap();
    rt.run_request(&paint).unwrap();
    open(&mut rt, apply_shaders::COMMAND);
    let panel = rt.shell.property_panel().active_spec().unwrap();
    let rows = panel.sections[0].controls.iter().map(PanelControlSpec::id);
    let rows: Vec<String> = rows.map(str::to_owned).collect();
    assert_eq!(rows, ["shader/shop-paint"]);
    press(&mut rt, &rows[0]);
    click(&mut rt, ON_BOX).unwrap();
    assert_eq!(box_shader(&mut rt).as_deref(), Some("shop-paint"));
}

#[test]
fn the_first_selected_shader_stays_after_a_merge() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let make = |rt: &mut Runtime, name| rt.workspace.create_colored_appearance(name, [9, 9, 9]);
    let [b, a] = ["B", "A"].map(|name| make(&mut rt, name).unwrap());
    open(&mut rt, shader_list::COMMAND);
    press(&mut rt, &format!("shader/{b}"));
    let can_merge = |rt: &Runtime| {
        let panel = rt.shell.property_panel().active_spec().unwrap();
        let merge = panel.sections[0]
            .controls
            .iter()
            .find(|it| it.id() == "Merge");
        matches!(merge, Some(PanelControlSpec::Button { enabled: true, .. }))
    };
    assert!(!can_merge(&rt), "one shader has no partner");
    press(&mut rt, &format!("shader/{a}"));
    assert!(can_merge(&rt));
    press(&mut rt, "Merge");
    let left = rt.workspace.document_appearances().unwrap();
    assert!(left.iter().any(|it| it.id == b) && left.iter().all(|it| it.id != a));
}

#[test]
fn the_library_forgets_a_folder_and_leaves_it_on_the_disk() {
    let _lease = crate::test_context::acquire();
    let place = tempfile::tempdir().unwrap();
    let options = place.path().join("options.yaml");
    let folder = place.path().join("shaders");
    std::fs::create_dir(&folder).unwrap();
    let path = folder.to_string_lossy().into_owned();
    let mut rt = runtime_over_box()
        .with_prompt_prefs_path(Some(options.clone()))
        .unwrap();
    for (text, count) in [("/no/such/folder", 0), (path.as_str(), 1), (&path, 1)] {
        open(&mut rt, shader_library::COMMAND);
        change(&mut rt, "Add Directory", PanelValue::Text(text.into()));
        assert!(rt.commit_studio_panel());
        let saved = serde_json::to_value(shader_library::load(&options).unwrap()).unwrap();
        assert_eq!(saved["folders"].as_array().unwrap().len(), count, "{text}");
    }
    let remove = PanelValue::Choice("Remove".into());
    change(&mut rt, &format!("folder/{path}"), remove);
    assert_eq!(shader_library::load(&options).unwrap(), Default::default());
    assert!(folder.is_dir());
}

#[test]
fn a_diagnostic_color_becomes_one_shader_and_an_own_shader_stays() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    open(&mut rt, diagnostic_color::ASSIGN);
    assert!(rt.commit_studio_panel());
    assert!(
        rt.status_message().contains("1 skipped"),
        "{}",
        rt.status_message()
    );
    open(&mut rt, diagnostic_color::COMMAND);
    change(&mut rt, "Color", PanelValue::Text("0 0 255".into()));
    click(&mut rt, ON_BOX).unwrap();
    change(&mut rt, "Color", PanelValue::Text("blue".into()));
    assert!(click(&mut rt, ON_BOX).is_err());
    open(&mut rt, diagnostic_color::ASSIGN);
    assert!(rt.commit_studio_panel());
    let rows = rt.workspace.document_appearances().unwrap();
    let blue = rows.iter().find(|it| it.name == "diag_0000FF").unwrap();
    assert_eq!(box_shader(&mut rt), Some(blue.id.clone()));
    open(&mut rt, diagnostic_color::ASSIGN);
    assert!(rt.commit_studio_panel());
    assert!(
        rt.status_message().contains("1 skipped"),
        "{}",
        rt.status_message()
    );
    undo(&mut rt);
    assert_eq!(box_shader(&mut rt), None, "one undo step");
}
