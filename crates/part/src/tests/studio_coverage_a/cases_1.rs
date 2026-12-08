// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn display_modes_visibility_template_precision_and_aa_windows() {
    assert_eq!(StudioObjectKind::Surface.category_name(), "surface");
    assert_eq!(StudioObjectKind::Curve.category_name(), "curve");
    for name in ["Top", "Front", "Right", "Side", "Perspective", "CustomIso"] {
        let win = StudioViewportWindow::standard(name);
        assert_eq!(win.name, name);
        assert!(win.grid_visible && win.camera.validate().is_ok());
    }

    let mut disp = StudioDisplayState {
        gpu_max_aa_samples: 2,
        ..Default::default()
    };
    let mut s1 = StudioSceneObject::surface("s1", unit_patch());
    s1.parent_group = Some("grp_keep".into());
    let mut s2 = StudioSceneObject::surface("s2", unit_patch());
    s2.parent_group = Some("grp_hide".into());
    disp.objects.insert("s1".into(), s1);
    disp.objects.insert("s2".into(), s2);
    disp.objects
        .insert("c1".into(), StudioSceneObject::curve("c1", unit_curve()));
    disp.groups.insert("grp_keep".into(), true);
    disp.groups.insert("grp_hide".into(), true);

    assert_eq!(disp.pick_object_by_id("missing"), None);
    assert_eq!(disp.pick_object_by_id("s1").as_deref(), Some("s1"));
    disp.set_picked_bounding_box_only(true);
    assert!(disp.objects["s1"].bbox_only && !disp.objects["s2"].bbox_only);
    disp.set_picked_cvs_and_hulls(true, true);
    assert!(disp.objects["s1"].show_cvs && disp.objects["s1"].show_hulls);
    disp.objects.get_mut("s2").unwrap().show_hulls = true;
    disp.set_hulls_scope_active();
    assert!(disp.objects["s1"].show_hulls && !disp.objects["s2"].show_hulls);
    for _ in 0..8 {
        disp.increase_draw_precision();
    }
    assert!(disp.chord_tolerance < 0.001 && disp.tessellation_grid == 128);
    disp.set_curve_line_width(3.5);
    assert_eq!(
        (
            disp.objects["c1"].line_width_px,
            disp.objects["s1"].line_width_px
        ),
        (3.5, 1.0)
    );
    disp.hide_unselected_surfaces();
    assert!(
        disp.objects["s1"].visible && !disp.objects["s2"].visible && disp.objects["c1"].visible
    );
    assert!(
        disp.groups["grp_keep"]
            && !disp.groups["grp_hide"]
            && disp.pick_object_by_id("s2").is_none()
    );
    disp.make_picked_invisible();
    assert!(!disp.objects["s1"].visible && !disp.objects["s1"].picked);
    disp.toggle_all_visibility();
    assert!(
        disp.objects["s1"].visible && disp.objects["s2"].visible && !disp.objects["c1"].visible
    );
    disp.make_all_visible();
    assert!(disp.objects.values().all(|o| o.visible));

    disp.pick_object_by_id("s2");
    assert_eq!(disp.template_picked(), vec!["s2".to_string()]);
    assert!(
        disp.objects["s2"].templated
            && !disp.objects["s2"].picked
            && disp.pick_object_by_id("s2").is_none()
    );
    let ref_col = [0.2, 0.4, 0.6, 1.0];
    disp.set_reference_color(ref_col);
    assert_eq!(disp.objects["s2"].draw_color, ref_col);
    assert_ne!(disp.objects["s1"].draw_color, ref_col);

    disp.click_with_pick_tool("s1");
    assert_eq!(
        (
            disp.last_pick_result.as_deref(),
            disp.last_snap_result.as_deref()
        ),
        (Some("s1"), Some("s1"))
    );
    disp.click_with_pick_tool("s2");
    assert_eq!(
        (
            disp.last_pick_result.as_deref(),
            disp.last_snap_result.as_deref()
        ),
        (None, Some("s2"))
    );
    disp.objects.get_mut("s1").unwrap().visible = false;
    disp.click_with_pick_tool("s1");
    assert_eq!(
        (
            disp.last_pick_result.as_deref(),
            disp.last_snap_result.as_deref()
        ),
        (None, None)
    );
    disp.click_with_pick_tool("nonexistent");
    disp.make_all_visible();

    disp.set_shaded_aa(true);
    assert!(disp.shaded_aa_enabled && disp.active_aa_samples == 2);
    disp.set_shaded_aa(false);
    assert_eq!(disp.active_aa_samples, 1);
    disp.request_aa_samples(2);
    assert_eq!((disp.active_aa_samples, disp.warnings.len()), (2, 0));
    disp.request_aa_samples(16);
    disp.request_aa_samples(16);
    assert_eq!((disp.active_aa_samples, disp.warnings.len()), (2, 1));

    disp.set_four_view_layout();
    assert_eq!(disp.windows.len(), 4);
    disp.hide_category_in_window("Top", "curve");
    disp.pick_in_window("Top", "c1");
    assert_eq!(disp.last_pick_result, None);
    disp.pick_in_window("Top", "s1");
    assert_eq!(disp.last_pick_result.as_deref(), Some("s1"));
    disp.pick_in_window("Front", "c1");
    assert_eq!(disp.last_pick_result.as_deref(), Some("c1"));
    disp.pick_in_window("MissingWin", "s1");
    assert_eq!(disp.last_pick_result, None);
    disp.toggle_type = "Grid".into();
    disp.toggle_scope = "Current Window".into();
    disp.invoke_toggle_in_window("Top");
    assert!(!disp.windows["Top"].grid_visible && disp.windows["Front"].grid_visible);
    disp.toggle_scope = "All Windows".into();
    disp.invoke_toggle_in_window("Top");
    assert!(!disp.windows["Top"].grid_visible);
    disp.set_single_perspective_layout();
    assert_eq!(disp.windows.len(), 1);

    disp.set_surface_transparency_pct(150.0);
    assert!(
        disp.surface_transparency_pct == 100.0 && disp.objects["s1"].draw_color[3].abs() < 1e-6
    );
    disp.click_overlapping("s1", "c1");
    assert_eq!(disp.last_pick_result.as_deref(), Some("c1"));
    disp.set_surface_transparency_pct(-10.0);
    disp.click_overlapping("s1", "c1");
    assert_eq!(
        (
            disp.surface_transparency_pct,
            disp.last_pick_result.as_deref()
        ),
        (0.0, Some("s1"))
    );
    disp.xray_categories.insert("curve".into());
    disp.click_overlapping("s1", "c1");
    assert_eq!(disp.last_pick_result.as_deref(), Some("c1"));
    disp.double_line_width_px = 4.0;
    disp.pick_curve_with_double_width("c1");
    assert!(disp.objects["c1"].picked && disp.objects["c1"].line_width_px == 4.0);
}
