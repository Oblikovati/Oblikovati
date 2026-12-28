// SPDX-License-Identifier: GPL-2.0-only
//! Document & file step helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::shared::{
    assert_assembly_has_zero_occurrences, assert_no_duplicate_tabs, assert_no_modal_prompt,
    assert_no_modal_prompt_while_closing, assert_part_has_zero_bodies, assert_ui_absent,
    assert_ui_contains_any, assert_zero_open_documents, click_control, create_document,
    ensure_app_running, ensure_open_document, list_documents, open_fixture_doc as open_fixture,
    right_click_control, tap_key,
};
use crate::{KEYSYM_CONTROL_L, world::BddWorld};
use oblikovati_api::wire::{CloseDocumentArgs, ListPropertiesArgs};
use std::path::PathBuf;

pub(super) fn stage_fixture_copy(world: &mut BddWorld, relative: &str, alias: &str) -> PathBuf {
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    let target = staged.parent().expect("staged fixture parent").join(alias);
    std::fs::copy(&staged, &target).expect("copy staged fixture to alias");
    target
}

pub(super) fn active_document_id(world: &BddWorld) -> u64 {
    let docs = list_documents(world);
    docs.iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .map(|d| d.id)
        .or(world.shell.active_document_id)
        .expect("expected an active document")
}

pub(super) fn close_active_document(world: &mut BddWorld, force: bool) {
    let id = active_document_id(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force })
        .expect("documents.close should succeed");
}

pub(super) fn press_ctrl(world: &mut BddWorld, key: char) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], key as u32)
        .unwrap_or_else(|err| panic!("press Ctrl+{key}: {err}"));
}

pub(super) fn assert_active_doc_type(world: &BddWorld, expected: &str, context: &str) {
    crate::steps::shell::live_controls::eventually(context, || {
        let docs = list_documents(world);
        let active = docs
            .iter()
            .find(|d| d.active)
            .or_else(|| docs.first())
            .ok_or_else(|| format!("{context}: expected an active document, got []"))?;
        if active.type_.eq_ignore_ascii_case(expected) {
            Ok(())
        } else {
            Err(format!(
                "{context}: expected active document type {expected:?}, got {:?}",
                active.type_
            ))
        }
    });
}

pub(super) fn assert_doc_properties_readable(world: &BddWorld) {
    let document = active_document_id(world);
    let res = world
        .client()
        .expect("wire client")
        .documents()
        .list_properties(&ListPropertiesArgs { document })
        .expect("documents.listProperties should succeed");
    assert!(
        res.properties.is_some(),
        "expected document properties list"
    );
}

pub(super) fn assert_tabs_present(world: &BddWorld, min: usize, context: &str) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs should succeed")
        .tabs
        .unwrap_or_default();
    assert!(
        tabs.len() >= min,
        "{context}: expected at least {min} tab(s), got {}",
        tabs.len()
    );
}

pub(super) fn template_chooser_is_open(world: &BddWorld) -> bool {
    world.query_widgets().ok().is_some_and(|nodes| {
        nodes
            .iter()
            .any(|n| n.role == "dialog" && n.name == "New document")
    })
}

pub(super) fn ensure_template_chooser_open(world: &mut BddWorld) {
    ensure_app_running(world);
    if !template_chooser_is_open(world) {
        crate::steps::shell::live_controls::click(world, "button", "New");
        crate::steps::expect::panel_open(world, &["New document"], true);
    }
}

pub(super) fn select_template_folder(world: &mut BddWorld, folder: &str) {
    ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "list item", folder);
    crate::steps::expect::widget_checked(world, &[folder], true);
}

pub(super) fn find_template_tile(world: &BddWorld, candidates: &[&str]) -> crate::a11y::A11yNode {
    crate::steps::shell::live_controls::eventually("template tile", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        candidates
            .iter()
            .find_map(|wanted| {
                nodes
                    .iter()
                    .find(|n| n.role == "check box" && n.name == *wanted)
                    .cloned()
            })
            .ok_or_else(|| {
                let tiles: Vec<_> = nodes
                    .iter()
                    .filter(|n| n.role == "check box")
                    .map(|n| n.name.as_str())
                    .collect();
                format!("template tile {candidates:?}: not found in {tiles:?}")
            })
    })
}

pub(super) fn select_template_tile(world: &mut BddWorld, candidates: &[&str]) {
    ensure_template_chooser_open(world);
    let node = find_template_tile(world, candidates);
    crate::steps::shell::live_controls::click_node(world, &node);
}

pub(super) fn double_click_template_tile(world: &mut BddWorld, candidates: &[&str]) {
    ensure_template_chooser_open(world);
    let node = find_template_tile(world, candidates);
    let pt = crate::steps::shell::live_controls::center(&node);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click template tile {:?}: {e}", node.name));
}

pub(super) fn choose_template_display(world: &mut BddWorld, option: &str) {
    ensure_template_chooser_open(world);
    crate::steps::shell::live_controls::click(world, "button", "Display");
    crate::steps::shell::live_controls::click(world, "list item", option);
}

pub(super) fn wait_active_doc_tab(world: &BddWorld) {
    let docs = list_documents(world);
    if let Some(active) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
        let stem = std::path::Path::new(&active.name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&active.name);
        let _ = crate::steps::shell::live_controls::eventually("active document tab", || {
            let nodes = crate::steps::shell::live_controls::nodes(world);
            nodes
                .iter()
                .find(|n| n.role == "tab" && (n.name == active.name || n.name == stem))
                .cloned()
                .ok_or_else(|| format!("tab {:?}/{stem:?} not yet visible", active.name))
        });
    }
}

pub(super) fn create_ready_part(world: &mut BddWorld, name: &str) -> u64 {
    let id = create_document(world, "part", name);
    wait_active_doc_tab(world);
    id
}

pub(super) fn open_fixture_and_record(world: &mut BddWorld, relative: &str) -> PathBuf {
    ensure_app_running(world);
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: staged.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("documents.open({}) failed: {e}", staged.display()));
    crate::steps::shell::shared::record_active_doc(world, &info);
    world.shell.active_document_path = Some(staged.clone());
    wait_active_doc_tab(world);
    staged
}

pub(super) fn dialog_is_open(world: &BddWorld, title: &str) -> bool {
    world
        .query_widgets()
        .ok()
        .is_some_and(|nodes| nodes.iter().any(|n| n.role == "dialog" && n.name == title))
}

pub(super) fn ensure_save_as_open(world: &mut BddWorld) {
    ensure_open_document(world, "part", "Part1");
    wait_active_doc_tab(world);
    if !dialog_is_open(world, "Save As") {
        press_ctrl(world, 's');
        let _ = crate::steps::shell::live_controls::await_control(world, "dialog", "Save As");
    }
}

pub(super) fn ensure_open_dialog_open(world: &mut BddWorld) {
    ensure_app_running(world);
    if !dialog_is_open(world, "Open") {
        press_ctrl(world, 'o');
        let _ = crate::steps::shell::live_controls::await_control(world, "dialog", "Open");
    }
}

pub(super) fn navigate_dialog_folder(
    world: &mut BddWorld,
    field_name: &str,
    folder: &std::path::Path,
) {
    let folder_str = folder.to_string_lossy().into_owned();
    crate::steps::shell::live_controls::click(world, "text", field_name);
    press_ctrl(world, 'a');
    world
        .type_text(&folder_str)
        .unwrap_or_else(|e| panic!("type folder path {folder_str:?}: {e}"));
    tap_key(world, "Return");
    crate::steps::expect::field_value(world, field_name, &folder_str);
}

pub(super) fn stage_and_navigate_folder(
    world: &mut BddWorld,
    field_name: &str,
    relative_dir: &str,
    extra_subdirs: &[&str],
) -> PathBuf {
    let staged = world
        .copy_pinned_fixture(relative_dir)
        .expect("copy pinned fixture directory");
    for sub in extra_subdirs {
        std::fs::create_dir_all(staged.join(sub))
            .unwrap_or_else(|e| panic!("create subdir {sub:?} in {}: {e}", staged.display()));
    }
    world.shell.staged_document_path = Some(staged.clone());
    navigate_dialog_folder(world, field_name, &staged);
    staged
}

pub(super) fn file_name_value(world: &BddWorld) -> String {
    crate::steps::shell::live_controls::await_control(world, "text", "File name").value
}

pub(super) fn close_active_tab_via_ui(world: &mut BddWorld) {
    let docs = list_documents(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .expect("expected an active document to close");
    let stem = std::path::Path::new(&active.name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&active.name);
    let close_btn = crate::steps::shell::live_controls::eventually("close tab button", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let full = format!("Close {}", active.name);
        let short = format!("Close {stem}");
        nodes
            .iter()
            .find(|n| n.role == "button" && (n.name == full || n.name == short))
            .cloned()
            .ok_or_else(|| format!("close button {full:?} / {short:?} not found"))
    });
    crate::steps::shell::live_controls::click_node(world, &close_btn);
}

pub(super) fn create_xy_sketch_wire(world: &mut BddWorld) -> i64 {
    let res = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&oblikovati_api::wire::CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
    world.sketch.active_sketch_index = Some(res.sketch_index);
    res.sketch_index
}

pub(super) fn draw_xy_rectangle_wire(world: &mut BddWorld, width: &str, height: &str) -> i64 {
    let sketch_index = create_xy_sketch_wire(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .rectangle(&oblikovati_api::wire::SketchRectangleArgs {
            sketch_index,
            width: width.to_owned(),
            height: height.to_owned(),
        })
        .expect("sketch.rectangle");
    sketch_index
}

pub(super) fn extrude_sketch_wire(world: &mut BddWorld, sketch_index: i64, distance: &str) {
    let args = format!(r#"{{"sketchIndex": {sketch_index}, "distance": "{distance}"}}"#);
    let args = oblikovati_api::json::JsonValue::parse(&args).expect("extrude arguments");
    world
        .client()
        .expect("wire client")
        .features()
        .add(&oblikovati_api::wire::AddFeatureArgs {
            kind: "extrude".into(),
            args,
        })
        .expect("features.add extrude");
}

pub(super) fn finish_active_sketch(world: &mut BddWorld) {
    click_control(world, "Finish Sketch");
    crate::steps::expect::text_absent(world, &["Finish Sketch"]);
}

pub(super) fn sketch_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .map_or(0, |s| s.len())
}

pub(super) fn stage_single_file_dir(
    world: &mut BddWorld,
    relative: &str,
    folder_name: &str,
) -> (PathBuf, String) {
    let src = world
        .copy_pinned_fixture(relative)
        .unwrap_or_else(|e| panic!("copy pinned fixture {relative}: {e}"));
    let file_name = src
        .file_name()
        .and_then(|s| s.to_str())
        .expect("fixture file name")
        .to_owned();
    let dir = world
        .ensure_scratch_dir()
        .expect("scratch dir")
        .join(folder_name);
    std::fs::create_dir_all(&dir).expect("create isolated fixture dir");
    let dst = dir.join(&file_name);
    std::fs::copy(&src, &dst).expect("copy fixture into isolated dir");
    world.shell.staged_document_path = Some(dir.clone());
    (dir, file_name)
}

pub(super) fn record_current_active_doc(world: &mut BddWorld) {
    let docs = list_documents(world);
    if let Some(active) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
        crate::steps::shell::shared::record_active_doc(world, active);
    }
}

pub(super) fn click_file_list_empty_space(world: &mut BddWorld) {
    let row = crate::steps::shell::live_controls::eventually("file list row", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        nodes
            .iter()
            .rfind(|n| {
                n.role == "list item"
                    && (n.name.ends_with(".opd")
                        || n.name.ends_with(".odd")
                        || n.name.ends_with(".oad")
                        || n.name.ends_with('/'))
            })
            .cloned()
            .ok_or_else(|| "no file list item found".to_owned())
    });
    let [x, y, w, h] = row.bounds.expect("file list row bounds");
    // Click well below the last row inside the file list area.
    world
        .click_at([x + (w / 2).max(10), y + h + 28])
        .expect("click empty space in file list");
    std::thread::sleep(std::time::Duration::from_millis(80));
}
