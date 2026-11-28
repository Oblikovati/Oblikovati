// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Repair Environment tools (repair-bodies-07..13, #3918).
use super::super::super::*;
use super::setup::{
    click_model_point, click_repair_ribbon_button, click_window_button, pan_clear_of_panel,
    saved_normal, set_saved_normal, unstitch_top_face_and_stitch_base3, window_button_enabled,
};
use super::{assert_active_repair_tool, assert_repair_status};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiRepairReverseMode, GuiRepairToolKind};
use oblikovati_model::feature::repair_bodies::RepairBodyStatus;

#[given("Transfer Surface is open")]
fn transfer_surface_open(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Transfer Surface");
    assert_active_repair_tool(world, GuiRepairToolKind::TransferSurface);
}

#[when("the user checks Create New Composite")]
fn check_create_new_composite(world: &mut ApplicationWorld) {
    click_window_button(world, "Transfer Surface", "Create New Composite");
}

#[then(
    "the destination body selector, gap tolerance and Maintain as surface controls are disabled."
)]
fn transfer_surface_controls_disabled(world: &mut ApplicationWorld) {
    assert!(!window_button_enabled(
        world,
        "Transfer Surface",
        "Select Destination Body"
    ));
    assert!(!window_button_enabled(
        world,
        "Transfer Surface",
        "Gap Tolerance"
    ));
    assert!(!window_button_enabled(
        world,
        "Transfer Surface",
        "Maintain as surface"
    ));
}

#[when("the user opens Reverse Normal and selects a face")]
fn open_reverse_normal_and_select_face(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Reverse Normal");
    pan_clear_of_panel(world);
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
}

#[then("a direction arrow appears and Apply becomes enabled")]
fn direction_arrow_and_apply_enabled(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    let arrow = env
        .normal_arrow
        .expect("expected projected normal direction arrow");
    let norm =
        (arrow.normal_3d[0].powi(2) + arrow.normal_3d[1].powi(2) + arrow.normal_3d[2].powi(2))
            .sqrt();
    assert!(
        norm > 0.99,
        "expected unit 3D face normal direction, got {arrow:?}"
    );
    let tip_3d = [
        arrow.origin_3d[0] + arrow.normal_3d[0] * 1.6,
        arrow.origin_3d[1] + arrow.normal_3d[1] * 1.6,
        arrow.origin_3d[2] + arrow.normal_3d[2] * 1.6,
    ];
    let origin_px = crate::HeadWindow::model_pixel(&world.app().window.native, arrow.origin_3d)
        .expect("expected normal origin projection");
    let tip_px = crate::HeadWindow::model_pixel(&world.app().window.native, tip_3d)
        .expect("expected normal tip projection");
    let dx = (tip_px[0] - origin_px[0]) as f64;
    let dy = (tip_px[1] - origin_px[1]) as f64;
    assert!(
        (dx * dx + dy * dy).sqrt() > 2.0,
        "expected visible non-degenerate screen-space normal arrow, origin={origin_px:?} tip={tip_px:?}"
    );
    assert!(
        window_button_enabled(world, "Reverse Normal", "Apply"),
        "expected Apply enabled after selecting face"
    );
}

#[when("the user chooses the second selection-mode icon")]
fn choose_second_selection_mode_lump(world: &mut ApplicationWorld) {
    click_window_button(world, "Reverse Normal", "Lump");
}

#[then("the status prompt asks for a lump to reverse.")]
fn status_prompt_asks_for_lump(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert_eq!(env.reverse_mode, GuiRepairReverseMode::Lump);
    assert!(
        env.status_prompt
            .as_deref()
            .is_some_and(|p| p.contains("lump to reverse")),
        "expected lump status prompt, got {:?}",
        env.status_prompt
    );
}

#[given(
    "the user unstitches one four-edge planar face and stitches the repair body back into a solid named Base3"
)]
fn unstitch_and_stitch_base3(world: &mut ApplicationWorld) {
    unstitch_top_face_and_stitch_base3(world);
}

#[given("Reverse Normal is open with a four-edge planar face of Base3 selected")]
fn reverse_normal_open_with_base3_face(world: &mut ApplicationWorld) {
    open_reverse_normal_and_select_face(world);
    let arrow = world
        .state()
        .repair_environment
        .expect("expected Repair env")
        .normal_arrow
        .expect("expected initial normal arrow");
    set_saved_normal(arrow.normal_3d);
}

#[then("the normal arrow reverses and Base3 displays a warning indicator")]
fn normal_reverses_and_base3_warning(world: &mut ApplicationWorld) {
    let before = saved_normal();
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    let after = env
        .normal_arrow
        .expect("expected reversed normal arrow")
        .normal_3d;
    let dot = before[0] * after[0] + before[1] * after[1] + before[2] * after[2];
    assert!(
        dot < -0.9,
        "expected opposite normal direction (dot < -0.9), before={before:?} after={after:?}"
    );
    assert_repair_status(
        world,
        RepairBodyStatus::Warning {
            orientation_issues: 4,
        },
    );
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("Base3[!]"),
        "expected warning indicator beside Base3, saw {model}"
    );
}

#[when("the user clicks Apply again while the face remains selected")]
fn click_apply_again_while_selected(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert!(
        env.selected_face_index.is_some(),
        "expected face to remain selected before second Apply"
    );
    click_window_button(world, "Reverse Normal", "Apply");
    world.pump(Vec::new());
}

#[then("the arrow returns to its earlier direction and Base3 displays a green check.")]
fn arrow_restored_and_base3_green_check(world: &mut ApplicationWorld) {
    let before = saved_normal();
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    let restored = env
        .normal_arrow
        .expect("expected restored normal arrow")
        .normal_3d;
    let dot = before[0] * restored[0] + before[1] * restored[1] + before[2] * restored[2];
    assert!(
        dot > 0.9,
        "expected restored normal direction (dot > 0.9), before={before:?} restored={restored:?}"
    );
    assert_repair_status(world, RepairBodyStatus::Valid);
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("Base3[OK]"),
        "expected green check beside Base3, saw {model}"
    );
}

#[given("the user reverses the normal of a four-edge planar face of Base3 once")]
fn reverse_base3_face_once(world: &mut ApplicationWorld) {
    reverse_normal_open_with_base3_face(world);
    click_window_button(world, "Reverse Normal", "Apply");
    click_window_button(world, "Reverse Normal", "Cancel");
}

#[when("the user runs Find Errors on the body")]
fn run_find_errors_on_body(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Find Errors");
    click_window_button(world, "Find Errors", "Select All");
    click_window_button(world, "Find Errors", "OK");
    world.pump(Vec::new());
}

#[then("the MCAD Software reports four Face Orientation Issues")]
fn reports_four_face_orientation_issues(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert_eq!(env.last_find_errors_issues, Some(4));
    assert_repair_status(
        world,
        RepairBodyStatus::Warning {
            orientation_issues: 4,
        },
    );
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("4FaceOrientationIssues"),
        "expected 4 Face Orientation Issues in browser, saw {model}"
    );
}

#[when("the user selects the body in Heal Errors and analyze at an allowable change of 0.010 mm")]
fn heal_errors_analyze_0_010(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Heal Errors");
    pan_clear_of_panel(world);
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
    click_window_button(world, "Heal Errors", "Analyze");
    world.pump(Vec::new());
}

#[then("the dialog reports four errors fixed at that allowable change")]
fn heal_dialog_reports_four_fixed(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert_eq!(env.heal_analyzed_fixed, Some((4, 0.010)));
    let text = super::super::super::world::squeezed(&world.window_text("Heal Errors"));
    assert!(
        text.contains("4errorsfixedat0.010mm"),
        "expected 4 errors fixed at 0.010 mm, saw {text}"
    );
}

#[then("the dialog closes and Base3 displays a green check.")]
fn heal_closes_and_base3_green_check(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry("Heal Errors").is_none(),
        "expected Heal Errors dialog closed"
    );
    assert_repair_status(world, RepairBodyStatus::Valid);
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("Base3[OK]"),
        "expected green check beside Base3 after healing, saw {model}"
    );
}

#[when("the user opens Edit Regions")]
fn open_edit_regions(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Edit Regions");
}

#[then("a Regions selector is shown and Apply is disabled before a selection")]
fn edit_regions_controls(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Edit Regions"));
    assert!(text.contains("Regions"), "saw {text}");
    assert!(!window_button_enabled(world, "Edit Regions", "Apply"));
}

#[when("the user closes it and opens Extract Loop")]
fn close_edit_regions_and_open_extract_loop(world: &mut ApplicationWorld) {
    click_window_button(world, "Edit Regions", "Cancel");
    click_repair_ribbon_button(world, "Extract Loop");
}

#[then("a Loop selector, Delete Wires option and disabled Apply are shown.")]
fn extract_loop_controls(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Extract Loop"));
    assert!(
        text.contains("Loop") && text.contains("DeleteWires"),
        "saw {text}"
    );
    assert!(!window_button_enabled(world, "Extract Loop", "Apply"));
}

#[when("the user opens Intersect Face")]
fn open_intersect_face(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Intersect Face");
}

#[then("it shows Face and Body choices and two Method icons")]
fn intersect_face_controls(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Intersect Face"));
    assert!(
        text.contains("Face")
            && text.contains("Body")
            && text.contains("Trim")
            && text.contains("Split"),
        "saw {text}"
    );
}

#[when("the user opens Boundary Trim")]
fn open_boundary_trim(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Boundary Trim");
}

#[then("Cutting Edges is active while Face or Loop and Apply are disabled initially")]
fn boundary_trim_controls(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Boundary Trim"));
    assert!(text.contains("CuttingEdges(Active)"), "saw {text}");
    assert!(!window_button_enabled(
        world,
        "Boundary Trim",
        "Face or Loop"
    ));
    assert!(!window_button_enabled(world, "Boundary Trim", "Apply"));
}

#[when("the user opens Extend Faces")]
fn open_extend_faces(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Extend Faces");
}

#[then("an edge selector and a 0.250 mm distance are shown and Apply is initially disabled.")]
fn extend_faces_controls(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Extend Faces"));
    assert!(
        text.contains("Edges") && text.contains("0.250mm"),
        "expected Edges and 0.250 mm in Extend Faces, saw {text}"
    );
    assert!(!window_button_enabled(world, "Extend Faces", "Apply"));
}

#[given("Boundary Patch is open in Repair with Automatic Edge Chain checked")]
fn boundary_patch_open_auto_chain(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Boundary Patch");
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert_eq!(env.active_tool, GuiRepairToolKind::BoundaryPatch);
    assert!(env.patch_auto_edge_chain);
}

#[given(
    "the converted body has a four-edge planar face whose source-space corners include (-20, -20, 0), (20, -20, 0) and (20, 20, 0) mm"
)]
fn verify_planar_face_corners(world: &mut ApplicationWorld) {
    let has_corner = world
        .app()
        .window
        .scene_triangles
        .iter()
        .flat_map(|t| t.positions.iter())
        .any(|p| (p[0] - 2.0).abs() < 0.05 && (p[1] + 2.0).abs() < 0.05 && p[2].abs() < 0.05);
    assert!(
        has_corner,
        "expected planar top face corner (20, -20, 0) mm = (2, -2, 0) cm in scene"
    );
}

#[when("the user selects the two straight face edges meeting at source-space (20, -20, 0) mm")]
fn select_two_straight_edges_meeting_at_corner(world: &mut ApplicationWorld) {
    pan_clear_of_panel(world);
    // Edge 1: (-2, -2, 0) -> (2, -2, 0), midpoint (0, -2, 0).
    assert!(click_model_point(world, [0.0, -2.0, 0.0]));
    // Edge 2: (2, -2, 0) -> (2, 2, 0), unobstructed point (2, -1, 0).
    assert!(click_model_point(world, [2.0, -1.0, 0.0]));
}

#[then("two edge entries and a green preview appear and OK and Apply become enabled")]
fn two_edges_and_green_patch_preview(world: &mut ApplicationWorld) {
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert_eq!(env.patch_edges.len(), 2, "expected 2 selected patch edges");
    assert!(env.patch_preview_active, "expected active patch preview");
    let text = super::super::super::world::squeezed(&world.window_text("Boundary Patch"));
    assert!(
        text.contains("Edge1") && text.contains("Edge2"),
        "saw {text}"
    );
    let has_green = world
        .app()
        .window
        .scene_triangles
        .iter()
        .any(|tri| tri.color[1] > 0.7 && tri.color[0] < 0.3 && tri.color[2] < 0.45);
    assert!(
        has_green,
        "expected green planar Boundary Patch preview triangles in viewport"
    );
    assert!(window_button_enabled(world, "Boundary Patch", "OK"));
    assert!(window_button_enabled(world, "Boundary Patch", "Apply"));
}

#[then("the dialog and preview close.")]
fn boundary_patch_dialog_and_preview_close(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry("Boundary Patch").is_none(),
        "expected Boundary Patch dialog closed"
    );
    let env = world
        .state()
        .repair_environment
        .expect("expected Repair env");
    assert!(!env.patch_preview_active);
    assert!(env.patch_edges.is_empty());
    assert!(!world.state().extrude_preview_active);
}
