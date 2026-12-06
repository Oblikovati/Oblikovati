// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn workspace_windows_listers_sbd_shelves_stages_and_variants() {
    let mut win = StudioWindowsState {
        canvases: vec![
            StudioCanvasEntry {
                name: "Side".into(),
                visible: true,
                source_modified_after_import: true,
            },
            StudioCanvasEntry {
                name: "Top".into(),
                visible: false,
                source_modified_after_import: false,
            },
        ],
        ..Default::default()
    };
    let rows = win.open_canvas_lister().to_vec();
    assert_eq!(rows[0].2.as_deref(), Some("File out-of-date"));
    assert_eq!(rows[1].2, None);

    assert_eq!(win.resolve_surface_tessellation_tol(0.05), 0.05);
    win.global_tessellation_on = true;
    win.global_tessellation_tol = 0.002;
    assert_eq!(win.resolve_surface_tessellation_tol(0.05), 0.002);

    assert!(!win.try_delete_cplane("XY") && win.prompt_message.is_some());
    win.cplanes.push(ConstructionPlaneAid::world("CustomCP"));
    assert!(win.try_delete_cplane("CustomCP") && !win.try_delete_cplane("MissingCP"));

    win.deviation_reports.push((
        "Gap1".into(),
        DeviationReport {
            needles: vec![],
            min_distance: 0.01,
            max_distance: 0.25,
            rms_distance: 0.12,
            max_point: [0.0; 3],
            out_of_tolerance_count: 1,
        },
    ));
    assert_eq!(win.open_deviation_table(), &[("Gap1".to_string(), 0.25)]);
    win.deviation_comb_colors = vec![("green", 0.05), ("red", 0.50)];
    win.set_max_display_threshold(0.20);
    assert_eq!(
        win.deviation_comb_colors,
        vec![("green", 0.05), ("grey", 0.50)]
    );

    win.floating_windows = vec![
        StudioFloatingWindow {
            x: 100,
            y: 100,
            monitor_connected: true,
        },
        StudioFloatingWindow {
            x: 2500,
            y: 100,
            monitor_connected: true,
        },
        StudioFloatingWindow {
            x: 200,
            y: 200,
            monitor_connected: false,
        },
    ];
    win.gather_floating_windows();
    assert_eq!(
        (win.floating_windows[0].x, win.floating_windows[1].x),
        (100, 80)
    );
    assert!(win.floating_windows[2].monitor_connected);

    let mut surfs = BTreeMap::new();
    surfs.insert("p1".into(), unit_patch());
    surfs.insert(
        "p3".into(),
        primitive_plane_with_options(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            5.0,
            5.0,
            Some(3),
            Some(2),
        )
        .unwrap(),
    );
    win.populate_info_window(&["p3".into()], &surfs);
    assert_eq!(
        (
            win.info_window_fields["U Degree"].as_str(),
            win.info_window_fields["U Spans"].as_str()
        ),
        ("3", "2")
    );
    win.populate_info_window(&["p1".into(), "p3".into()], &surfs);
    assert_eq!(win.info_window_fields["U Degree"], "—");
    win.populate_info_window(&["p1".into(), "p1".into()], &surfs);
    assert_eq!(win.info_window_fields["U Degree"], "1");

    win.show_layer_bar(12);
    assert!(!win.layer_bar_scroll_arrows);
    win.show_layer_bar(13);
    assert!(win.layer_bar_scroll_arrows);

    win.next_markup();
    win.markups = vec!["M1".into(), "M2".into()];
    win.next_markup();
    assert_eq!(win.active_markup_idx, 1);
    win.next_markup();
    assert_eq!(win.active_markup_idx, 0);

    win.history_nodes = vec![("Fillet1".into(), vec!["s1".into(), "s2".into()])];
    assert_eq!(win.highlight_history_inputs("Fillet1").len(), 2);
    assert!(win.highlight_history_inputs("None").is_empty());

    win.object_lister_rows = vec!["door_L".into(), "door_R".into(), "hood".into()];
    assert_eq!(win.search_object_lister("door*").len(), 2);
    assert_eq!(win.next_search_match(), Some("door_R"));
    assert_eq!(win.next_search_match(), Some("door_L"));
    assert!(win.search_object_lister("roof*").is_empty() && win.next_search_match().is_none());

    assert!(!win.reload_referenced_file());
    win.referenced_file = Some(StudioReferencedFile {
        revision: 1,
        disk_revision: 2,
        patch: unit_patch(),
        disk_patch: unit_patch(),
        local_shader_override: Some("Chrome".into()),
    });
    assert!(win.reload_referenced_file());
    assert_eq!(win.referenced_file.as_ref().unwrap().revision, 2);
    assert_eq!(
        win.referenced_file
            .as_ref()
            .unwrap()
            .local_shader_override
            .as_deref(),
        Some("Chrome")
    );

    win.sbd_nodes.insert(
        "Grp".into(),
        StudioSbdNode {
            name: "Grp".into(),
            parent: None,
            children: vec!["Leaf".into()],
        },
    );
    win.sbd_nodes.insert(
        "Leaf".into(),
        StudioSbdNode {
            name: "Leaf".into(),
            parent: Some("Grp".into()),
            children: vec![],
        },
    );
    assert_eq!(win.open_sbd(), &[("Grp".to_string(), "Leaf".to_string())]);
    assert!(
        !win.delete_sbd_group("Missing") && win.delete_sbd_group("Grp") && win.sbd_nodes.is_empty()
    );

    win.custom_shelves.insert(
        "MyShelf".into(),
        vec![
            StudioShelfItem {
                plugin_loaded: false,
                greyed_out: false,
                invoked_count: 0,
            },
            StudioShelfItem {
                plugin_loaded: true,
                greyed_out: true,
                invoked_count: 1,
            },
        ],
    );
    win.refresh_shelves();
    assert!(
        win.custom_shelves["MyShelf"][0].greyed_out && !win.custom_shelves["MyShelf"][1].greyed_out
    );

    win.stages.insert("StageA".into(), vec!["p1".into()]);
    assert!(win.is_object_in_current_stage("p1") && !win.is_object_in_current_stage("p3"));

    let mut shell = StudioShellState::default();
    assert!(win.restore_variant("NoSuch", &surfs, &mut shell).is_err());
    win.variants.insert(
        "Sport".into(),
        StudioVariant {
            name: "Sport".into(),
            hidden_objects: BTreeSet::from(["p1".into(), "deleted_srf".into()]),
            shading_preset: StudioMaterialPreset::Chrome,
            referenced_surfaces: vec!["p1".into(), "deleted_srf".into()],
        },
    );
    win.restore_variant("Sport", &surfs, &mut shell).unwrap();
    assert_eq!(shell.material_preset, StudioMaterialPreset::Chrome);
    assert_eq!(win.hidden_objects, BTreeSet::from(["p1".to_string()]));
    assert_eq!(win.warning_log.len(), 1);
}
