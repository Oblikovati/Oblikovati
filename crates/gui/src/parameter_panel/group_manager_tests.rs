// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for inline parameter group management.
use super::*;
use crate::{GuiParameterGroup, GuiParameterRow, GuiParameterSnapshot};
use oblikovati_api::wire::{ParameterDetail, ParameterInfo};

fn sample_snapshot() -> GuiParameterSnapshot {
    GuiParameterSnapshot {
        document_name: "Part1".into(),
        update: Default::default(),
        document: 1,
        rows: vec![
            GuiParameterRow {
                parameter: 1,
                detail: ParameterDetail {
                    parameter_info: ParameterInfo {
                        name: "d0".into(),
                        expression: "10 mm".into(),
                        value: "10.000".into(),
                        kind: "model".into(),
                        ..Default::default()
                    },
                    model_value: 10.0,
                    ..Default::default()
                },
                tolerance_text: String::new(),
                model_value_text: "10.000 mm".into(),
                has_groups: true,
                is_length: true,
                feature_consumers: Vec::new(),
                engineering: None,
            },
            GuiParameterRow {
                parameter: 2,
                detail: ParameterDetail {
                    parameter_info: ParameterInfo {
                        name: "Width".into(),
                        expression: "20 mm".into(),
                        value: "20.000".into(),
                        kind: "user".into(),
                        ..Default::default()
                    },
                    model_value: 20.0,
                    ..Default::default()
                },
                tolerance_text: String::new(),
                model_value_text: "20.000 mm".into(),
                has_groups: false,
                is_length: true,
                feature_consumers: Vec::new(),
                engineering: None,
            },
        ],
        linked_tables: Vec::new(),
        link_sources: Vec::new(),
        groups: vec![GuiParameterGroup {
            key: "grp1".into(),
            display_name: "Dimensions".into(),
            client_id: "user".into(),
            members: vec![1],
        }],
    }
}

#[test]
fn group_manager_draws_groups_create_and_selected_controls() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();

    let snapshot = sample_snapshot();
    let mut mgr = ParameterGroupManager {
        internal_name: "grp2".into(),
        create_display_name: "Custom".into(),
        client_id: "client".into(),
        selected: Some("grp1".into()),
        edit_display_name: "Renamed".into(),
        delete_parameters: false,
        pending: None,
    };
    mgr.synchronize(Some(&snapshot));

    let mut actions = Vec::new();
    let ui = ctx.frame();
    ui.window("Parameter Groups Probe").build(|| {
        mgr.draw_groups(ui, &snapshot, &mut actions);
        mgr.draw_create(ui, snapshot.document, &mut actions);
        mgr.draw_selected(ui, snapshot.document, &mut actions);
    });
    ctx.render();

    // Exercise acknowledge on success and error paths.
    let create = GuiParameterGroupAction::Create {
        document: 1,
        internal_name: "grp2".into(),
        display_name: "Custom".into(),
        client_id: "client".into(),
    };
    mgr.pending = Some(create.clone());
    assert!(mgr.acknowledge(&create, Ok(())).is_none());
    let rename = GuiParameterGroupAction::Rename {
        document: 1,
        internal_name: "grp1".into(),
        display_name: "Renamed".into(),
    };
    mgr.pending = Some(rename.clone());
    assert!(mgr.acknowledge(&rename, Err("failed".into())).is_some());
    mgr.synchronize(None);
    assert!(mgr.selected.is_none());
}
