// SPDX-License-Identifier: GPL-2.0-only
//! Each wire method has one owner and one store (#4308): add-in commands use the command catalog,
//! a lighting style sets the light rig, and an unavailable operation gives a named error.

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::create_document,
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn with_host(check: impl FnOnce(&dyn oblikovati_api::client::Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_document(&host, "part", "Part1");
    check(&host);
}

#[test]
fn an_addin_command_is_in_the_catalog_and_obeys_its_enabled_state() {
    with_host(|host| {
        let command = json!({"id": "cam.mill", "displayName": "Mill", "ribbon": "Part"});
        call(host, METHOD_COMMANDS_CREATE, command.clone());
        assert!(call_err(host, METHOD_COMMANDS_CREATE, command).contains("cam.mill"));
        let listed = call(host, METHOD_COMMANDS_LIST, json!({}));
        assert!(listed.to_string().contains("cam.mill"), "{listed}");
        let execute = json!({"id": "cam.mill"});
        call(host, METHOD_COMMANDS_EXECUTE, execute.clone());
        let off = json!({"id": "cam.mill", "active": false, "enabled": false});
        call(host, METHOD_COMMANDS_SET_STATE, off);
        assert!(call_err(host, METHOD_COMMANDS_EXECUTE, execute).contains("cam.mill"));
        let unnamed = json!({"id": " ", "displayName": "X"});
        assert!(call_err(host, METHOD_COMMANDS_CREATE, unnamed).contains("non-empty"));
        let ribbon = json!({"id": "a.b", "displayName": "X", "ribbon": "Kitchen"});
        assert!(call_err(host, METHOD_COMMANDS_CREATE, ribbon).contains("Kitchen"));
    });
}

#[test]
fn a_lighting_style_replaces_the_lights_and_the_view_shadows() {
    with_host(|host| {
        let lights = |reply: Value| reply["lights"].as_array().map_or(0, Vec::len);
        assert_eq!(
            lights(call(host, METHOD_LIGHTING_LIST_LIGHTS, json!({}))),
            1
        );
        let before = call(host, METHOD_VIEW_GET_SHADOWS, json!({}));
        call(
            host,
            METHOD_LIGHTING_SET_STYLE,
            json!({"name": "Three Point"}),
        );
        assert_eq!(
            lights(call(host, METHOD_LIGHTING_LIST_LIGHTS, json!({}))),
            3
        );
        let after = call(host, METHOD_VIEW_GET_SHADOWS, json!({}));
        assert_ne!(before, after);
        let error = call_err(host, METHOD_LIGHTING_SET_STYLE, json!({"name": "Disco"}));
        assert!(error.contains("Disco"), "{error}");
        let image = json!({"filePath": "/no/such.hdr"});
        let error = call_err(host, METHOD_ENVIRONMENT_LOAD_IMAGE, image);
        assert!(error.contains("/no/such.hdr"), "{error}");
        let error = call_err(host, METHOD_ENVIRONMENT_SET, json!({"preset": "Studio"}));
        assert!(error.contains("Studio"), "{error}");
        call(host, METHOD_ENVIRONMENT_SET, json!({"preset": "None"}));
        let dark = json!({"index": 0, "light": {"intensity": -1.0}});
        let error = call_err(host, METHOD_LIGHTING_SET_LIGHT, dark);
        assert!(error.contains("intensity -1"), "{error}");
    });
}

#[test]
fn unavailable_operations_give_a_named_error_and_are_not_listed_as_supported() {
    let supported = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    with_host(|host| {
        for method in [
            METHOD_SHEET_METAL_UNFOLD,
            METHOD_FLAT_PATTERN_FACES,
            METHOD_STYLES_IMPORT_LIBRARY,
            METHOD_SCRIPT_RUN,
            METHOD_WIRE_OFFSET_PLANAR,
        ] {
            let error = call_err(host, method, json!({}));
            assert!(error.contains("not supported yet"), "{method}: {error}");
            assert!(error.contains(method), "{method}: {error}");
            assert!(supported.iter().all(|name| name != method), "{method}");
        }
    });
}

#[test]
fn pdf_import_converts_points_to_centimetres_and_refuses_other_content() {
    let path = std::env::temp_dir().join(format!("oblikovati_pdf_{}.pdf", std::process::id()));
    with_host(|host| {
        // 72 PDF units are one inch.
        std::fs::write(&path, b"%PDF-1.4\n0 0 m\n72 0 l\n").unwrap();
        let args = json!({"path": path, "plane": "XY"});
        let reply = call(host, METHOD_IMPORT_PDF, args.clone());
        assert_eq!(reply["entityCount"], 1, "{reply}");
        let entities = call(host, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
        assert!(entities.to_string().contains("2.54"), "{entities}");
        std::fs::write(&path, b"%PDF-1.4\nnothing").unwrap();
        let error = call_err(host, METHOD_IMPORT_PDF, args.clone());
        assert!(error.contains("expected straight paths"), "{error}");
        std::fs::write(&path, b"plain text").unwrap();
        let error = call_err(host, METHOD_IMPORT_PDF, args);
        assert!(error.contains("%PDF"), "{error}");
    });
    std::fs::remove_file(&path).unwrap();
}
