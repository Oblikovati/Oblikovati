// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for live Wayland Assembly Mirror Components BDD scenarios.
use super::super::*;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use std::path::PathBuf;

pub(super) const DIALOG_TITLE: &str = "Mirror Components";
pub(super) const ASSEMBLY_FIXTURE: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
pub(super) const COMPONENT_FIXTURE: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

pub(super) fn norm(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn click_point(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let button = oblikovati_viewport::ViewportButton::Left;
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn runs_in_window<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> Vec<&'a diagnostics::RenderedRun> {
    let Some(([x0, y0], [w, h])) = diagnostics::window_geometry(title) else {
        return Vec::new();
    };
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let [cx, cy] = run.center();
            cx >= x0 && cx <= x0 + w && cy >= y0 && cy <= y0 + h
        })
        .collect()
}

pub(super) fn find_run_in_window<'a>(
    world: &'a ApplicationWorld,
    title: &str,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let target = norm(label);
    let runs = runs_in_window(world, title);
    runs.iter()
        .copied()
        .find(|run| norm(&run.text) == target)
        .unwrap_or_else(|| {
            let shown: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("expected {label:?} in window {title:?}, which shows {shown:?}")
        })
}

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, text: &str) {
    let center = find_run_in_window(world, DIALOG_TITLE, text).center();
    click_point(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_dialog_occurrence(world: &mut ApplicationWorld, text: &str, index: usize) {
    let target = norm(text);
    let runs: Vec<_> = runs_in_window(world, DIALOG_TITLE)
        .into_iter()
        .filter(|run| norm(&run.text) == target)
        .collect();
    let run = runs
        .get(index)
        .unwrap_or_else(|| panic!("expected {text:?} #{index} in {DIALOG_TITLE}, got {runs:?}"));
    click_point(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn click_browser_occurrence(world: &mut ApplicationWorld, name: &str) {
    let center = find_run_in_window(world, "Model", name).center();
    click_point(world, diagnostics::pointer_pixels(center));
}

pub(super) fn stage_assembly_fixture(world: &mut ApplicationWorld) -> PathBuf {
    let root = scenario_root();
    let asm_src = root.join(ASSEMBLY_FIXTURE);
    let comp_src = root.join(COMPONENT_FIXTURE);
    let scratch = tempfile::tempdir().expect("stage temp dir for assembly mirror");
    let asm_dst = scratch
        .path()
        .join("rigid-assembly-separated-relative-candidate.oad");
    let comp_dir = scratch.path().join("extrusion");
    std::fs::create_dir_all(&comp_dir).expect("create staged extrusion dir");
    let comp_dst = comp_dir.join("extrusion-rect-8mm.opd");
    std::fs::copy(&asm_src, &asm_dst).expect("copy staged .oad");
    std::fs::copy(&comp_src, &comp_dst).expect("copy staged .opd");
    world.saved_path = Some(asm_dst.clone());
    world.scratch = Some(scratch);
    asm_dst
}

pub(super) fn open_staged_assembly(world: &mut ApplicationWorld) {
    let path = world
        .saved_path
        .clone()
        .unwrap_or_else(|| stage_assembly_fixture(world));
    world.open_fixture(&path);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_mirror_components(world: &mut ApplicationWorld) {
    let center = find_run_in_window(world, "##application-ribbon", "Mirror").center();
    click_point(world, diagnostics::pointer_pixels(center));
    assert!(
        diagnostics::window_geometry(DIALOG_TITLE).is_some(),
        "expected {DIALOG_TITLE} dialog to open"
    );
}

pub(super) fn select_layout2_and_yz(world: &mut ApplicationWorld) {
    open_mirror_components(world);
    click_browser_occurrence(world, "LayoutComponent:2");
    click_dialog_control(world, "YZ Plane");
}

pub(super) fn clear_file_name_rule_and_blur(world: &mut ApplicationWorld) {
    let rule_run = runs_in_window(world, DIALOG_TITLE)
        .into_iter()
        .find(|run| norm(&run.text).contains("SourceFileName>_MIR"))
        .unwrap_or_else(|| panic!("expected File Name rule input with <Source File Name>_MIR"));
    click_point(world, diagnostics::pointer_pixels(rule_run.center()));
    let ctrl = ViewportModifiers {
        control: !cfg!(target_os = "macos"),
        super_key: cfg!(target_os = "macos"),
        ..Default::default()
    };
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::A,
            layout_key: ViewportPhysicalKey::A,
            pressed: true,
            command: None,
            modifiers: ctrl,
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::A,
            layout_key: ViewportPhysicalKey::A,
            pressed: false,
            command: None,
            modifiers: ctrl,
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Backspace,
            layout_key: ViewportPhysicalKey::Backspace,
            pressed: true,
            command: None,
            modifiers: Default::default(),
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Backspace,
            layout_key: ViewportPhysicalKey::Backspace,
            pressed: false,
            command: None,
            modifiers: Default::default(),
        }),
    ]);
    click_dialog_control(world, "File Name");
}

pub(super) fn checkbox_is_checked(world: &ApplicationWorld, label: &str) -> bool {
    world.checked(&norm(label))
}

pub(super) fn dialog_texts(world: &ApplicationWorld) -> Vec<String> {
    runs_in_window(world, DIALOG_TITLE)
        .into_iter()
        .map(|run| run.text.clone())
        .collect()
}

pub(super) fn dialog_has(world: &ApplicationWorld, label: &str) -> bool {
    let target = norm(label);
    runs_in_window(world, DIALOG_TITLE)
        .into_iter()
        .any(|run| norm(&run.text) == target)
}

pub(super) fn dialog_status_markers(world: &ApplicationWorld) -> Vec<String> {
    runs_in_window(world, DIALOG_TITLE)
        .into_iter()
        .filter(|run| matches!(run.text.as_str(), "[M]" | "[R]" | "[X]"))
        .map(|run| run.text.clone())
        .collect()
}
