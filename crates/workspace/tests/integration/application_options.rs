// SPDX-License-Identifier: GPL-2.0-only
//! Each option has an effect, or the setter refuses it by name; the options stay after a restart
//! (#4394).

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, types::*, wire::*};
use oblikovati_workspace::{MemoryDocumentFiles, ViewLooks, Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn on_host(run: impl FnOnce(&dyn Caller)) -> (Workspace<MemoryDocumentFiles>, MemoryDocumentFiles) {
    let files = MemoryDocumentFiles::default();
    let mut ws = Workspace::new(files.clone());
    let mut guids = SeqGuids::default();
    run(&WorkspaceHost::new(&mut ws, &mut guids, "0.171.0"));
    (ws, files)
}

fn group(host: &dyn Caller, name: &str) -> Value {
    call(host, METHOD_OPTIONS_GET_GROUP, json!({"group": name}))[name].clone()
}

fn with(mut group: Value, field: &str, value: Value) -> Value {
    group[field] = value;
    group
}

fn set_group(name: &str, group: Value) -> Value {
    json!({"group": name, name: group})
}

fn create(host: &dyn Caller, kind: &str) -> u64 {
    let args = json!({"type": kind, "name": kind});
    call(host, METHOD_DOCUMENTS_CREATE, args)["id"]
        .as_u64()
        .unwrap()
}

fn save_as(host: &dyn Caller, id: u64, path: &str) {
    let args = json!({"document": id, "newFullDocumentName": path});
    call(host, METHOD_DOCUMENTS_SAVE_AS, args);
}

fn display_mode(host: &dyn Caller) -> Value {
    call(host, METHOD_VIEW_GET_DISPLAY_MODE, json!({}))["mode"].clone()
}

#[test]
fn an_option_that_nothing_reads_is_refused_by_name() {
    on_host(|host| {
        for (name, field, value) in [
            ("general", "startupAction", json!(99)),
            ("display", "lockToSelection", json!(true)),
            ("display", "cubeSizePx", json!(5)),
            ("display", "cubeInactiveOpacity", json!(1.5)),
            ("part", "chamferFlatCorners", json!(false)),
            ("sketch", "autoProjectOrigin", json!(true)),
            ("save", "thumbnail", json!(77)),
            ("save", "oldVersionsToKeep", json!(-1)),
        ] {
            let now = group(host, name);
            let changed = set_group(name, with(now.clone(), field, value));
            let refusal = call_err(host, METHOD_OPTIONS_SET_GROUP, changed).to_string();
            assert!(refusal.contains(field), "{name}: {refusal}");
            assert_eq!(group(host, name), now, "{name} stays");
            call(host, METHOD_OPTIONS_SET_GROUP, set_group(name, now));
        }
    });
}

#[test]
fn a_new_document_and_a_new_view_use_the_new_window_options() {
    on_host(|host| {
        let first = create(host, "part");
        let before = display_mode(host);
        let options = call(host, METHOD_DISPLAY_GET_OPTIONS, json!({}));
        let wireframe = json!(WIREFRAME_RENDERING.0);
        let wanted = with(options, "newWindowDisplayMode", wireframe.clone());
        call(host, METHOD_DISPLAY_SET_OPTIONS, wanted.clone());
        assert_eq!(display_mode(host), before, "an open window keeps its mode");
        create(host, "part");
        assert_eq!(display_mode(host), wireframe);
        call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": first}));
        assert_eq!(display_mode(host), before, "each document has its mode");
        let unknown = with(wanted, "newWindowProjection", json!(12345));
        let refusal = call_err(host, METHOD_DISPLAY_SET_OPTIONS, unknown).to_string();
        assert!(refusal.contains("newWindowProjection"), "{refusal}");
    });
}

#[test]
fn own_window_settings_of_a_document_need_the_override() {
    on_host(|host| {
        create(host, "part");
        let settings = call(host, METHOD_DOCUMENT_GET_DISPLAY_SETTINGS, json!({}));
        let own = with(
            settings,
            "newWindowDisplayMode",
            json!(WIREFRAME_RENDERING.0),
        );
        let set = |settings: &Value| json!({"settings": settings});
        let method = METHOD_DOCUMENT_SET_DISPLAY_SETTINGS;
        let refusal = call_err(host, method, set(&own)).to_string();
        assert!(refusal.contains("displayModeSource"), "{refusal}");
        let own = with(
            own,
            "displayModeSource",
            json!(OVERRIDE_DISPLAY_MODE_SOURCE.0),
        );
        assert_eq!(call(host, method, set(&own)), own);
        call(host, METHOD_VIEWS_ADD, json!({}));
        assert_eq!(display_mode(host), json!(WIREFRAME_RENDERING.0));
    });
}

#[test]
fn a_save_keeps_the_chosen_number_of_old_versions() {
    let (_, files) = on_host(|host| {
        let save = with(group(host, "save"), "oldVersionsToKeep", json!(2));
        call(host, METHOD_OPTIONS_SET_GROUP, set_group("save", save));
        let part = create(host, "part");
        for _ in 0..4 {
            save_as(host, part, "/work/a.opd");
        }
    });
    let old = |number: u8| files.contains(format!("/work/OldVersions/a.{number}.opd"));
    assert_eq!([1, 2, 3].map(old), [true, true, false]);
}

#[test]
fn a_save_also_saves_the_changed_documents_that_it_uses_when_the_option_is_on() {
    for on in [false, true] {
        on_host(|host| {
            let save = with(group(host, "save"), "saveDependents", json!(on));
            call(host, METHOD_OPTIONS_SET_GROUP, set_group("save", save));
            let source = create(host, "part");
            let width = json!({"name": "width", "expression": "2 mm"});
            call(host, METHOD_PARAMETERS_ADD, width);
            save_as(host, source, "/work/source.opd");
            let user = create(host, "part");
            let link = json!({"sourceDocument": "source.opd", "linked": ["width"]});
            call(host, METHOD_PARAMETERS_DERIVED_TABLES_ADD, link);
            save_as(host, user, "/work/user.opd");
            call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": source}));
            let wider = json!({"name": "width", "expression": "5 mm"});
            call(host, METHOD_PARAMETERS_SET, wider);
            call(host, METHOD_DOCUMENTS_SAVE, json!({"document": user}));
            let documents = call(host, METHOD_DOCUMENTS_LIST, json!({}));
            let rows = documents["documents"].as_array().unwrap();
            let row = rows.iter().find(|row| row["id"] == json!(source)).unwrap();
            assert_eq!(row["dirty"].as_bool().unwrap_or(false), !on, "{row}");
        });
    }
}

#[test]
fn the_options_stay_after_a_restart() {
    let (first, _) = on_host(|host| {
        let general = with(
            group(host, "general"),
            "startupAction",
            json!(STARTUP_NEW_PART.0),
        );
        call(
            host,
            METHOD_OPTIONS_SET_GROUP,
            set_group("general", general),
        );
        let display = with(group(host, "display"), "cubeSizePx", json!(200));
        call(
            host,
            METHOD_OPTIONS_SET_GROUP,
            set_group("display", display),
        );
    });
    let saved = first.saved_options().unwrap();
    let mut next = Workspace::new(MemoryDocumentFiles::default());
    assert!(!next.starts_with_new_part());
    next.restore_options(saved.clone()).unwrap();
    assert!(next.starts_with_new_part());
    assert_eq!(next.display_options().cube_size_px, 200);
    assert_eq!(next.saved_options().unwrap(), saved);
    let display = with(saved["display"].clone(), "cubeSizePx", json!(3));
    let refusal = next.restore_options(with(saved, "display", display));
    assert!(refusal.unwrap_err().contains("cubeSizePx 3"));
    assert_eq!(next.display_options().cube_size_px, 200);
}

#[test]
fn an_old_options_file_does_not_turn_the_flat_chamfer_corners_off() {
    let mut desktop = Workspace::new(MemoryDocumentFiles::default());
    let saved = desktop.saved_options().unwrap();
    let part = with(saved["part"].clone(), "chamferFlatCorners", json!(false));
    desktop.restore_options(with(saved, "part", part)).unwrap();
    assert!(desktop.part_options().chamfer_flat_corners);
}

#[test]
fn marking_menus_display_and_keymap_default_aliases_stay_after_a_restart() {
    use oblikovati_api::types::{BASE_ENVIRONMENT, QUADRANT_NORTH};
    use oblikovati_command_core::{MarkingMenuDisplay, MarkingMenuOverflow, MarkingMenuStyle};

    let (mut first, _) = on_host(|host| {
        let menu = json!({
            "menu": {
                "environment": BASE_ENVIRONMENT.0,
                "quadrants": [{"quadrant": QUADRANT_NORTH.0, "commandId": "Modify.Chamfer"}],
                "overflow": ["Inspect.Measure"]
            }
        });
        call(host, METHOD_UI_SET_MARKING_MENU, menu);
    });
    first
        .change_keymap(|keymap| {
            keymap.enable_default_aliases(false);
            Ok(())
        })
        .unwrap();
    let custom_display = MarkingMenuDisplay {
        classic: true,
        style: MarkingMenuStyle::TextOnly,
        overflow: MarkingMenuOverflow::Short,
    };
    first.preferences_mut().marking_menu_display = custom_display;

    let saved = first.saved_options().unwrap();
    let mut next = Workspace::new(MemoryDocumentFiles::default());
    assert!(next.keymap().default_aliases());
    next.restore_options(saved.clone()).unwrap();
    assert!(!next.keymap().default_aliases());
    assert_eq!(next.preferences().marking_menu_display, custom_display);
    let restored_menu = next.preferences().marking_menus.get(BASE_ENVIRONMENT);
    assert_eq!(
        restored_menu.quadrants.as_ref().unwrap()[0].command_id,
        "Modify.Chamfer"
    );
    assert_eq!(next.saved_options().unwrap(), saved);
}

#[test]
fn the_looks_of_the_views_stay_after_a_restart_and_an_old_file_has_the_usual_ones() {
    let mut first = Workspace::new(MemoryDocumentFiles::default());
    let looks = ViewLooks {
        draw_precision: 0.9,
        smooth_lines: true,
        line_samples: 8,
        picked_width: 4.5,
        ..ViewLooks::default()
    };
    first.keep_view_looks(looks).unwrap();
    let saved = first.saved_options().unwrap();
    let mut next = Workspace::new(MemoryDocumentFiles::default());
    next.restore_options(saved.clone()).unwrap();
    assert_eq!(next.view_looks(), looks);
    for (wrong, told) in [
        (json!({"drawPrecision": 7}), "draw precision [7.0]"),
        (json!({"faceSamples": 0}), "samples [0, 4]"),
        (json!({"pickedWidth": 40}), "line widths [2.0, 40.0]"),
    ] {
        let wrong = with(saved.clone(), "viewLooks", wrong);
        let refusal = next.restore_options(wrong).unwrap_err();
        assert!(refusal.contains(told), "{refusal}");
    }
    let mut old = saved;
    old.as_object_mut().unwrap().remove("viewLooks");
    let mut third = Workspace::new(MemoryDocumentFiles::default());
    third.restore_options(old).unwrap();
    assert_eq!(third.view_looks(), ViewLooks::default());
}

/// The depth stays after a restart, and the open documents lose their oldest edits at once (#4405).
#[test]
fn the_undo_depth_stays_after_a_restart_and_shortens_the_history() {
    let (mut first, _) = on_host(|host| {
        create(host, "part");
        for index in 0..5 {
            let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"],
                "offset": format!("{} mm", index + 1)});
            call(host, METHOD_WORK_PLANES_CREATE, plane);
        }
    });
    first.set_undo_depth(3).unwrap();
    let steps = |ws: &mut Workspace<MemoryDocumentFiles>| {
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(ws, &mut guids, "0.171.0");
        let listed = call(&host, METHOD_TRANSACTION_HISTORY, json!({}));
        listed["entries"].as_array().map_or(0, Vec::len)
    };
    assert_eq!(steps(&mut first), 3);
    let saved = first.saved_options().unwrap();
    let mut next = Workspace::new(MemoryDocumentFiles::default());
    next.restore_options(saved).unwrap();
    assert_eq!(next.preferences().options.undo_depth, 3);
}
