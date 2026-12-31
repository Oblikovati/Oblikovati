// SPDX-License-Identifier: GPL-2.0-only
//! Work features in the view and in the browser: a sketch that starts on them, the preview of an
//! edit, a laser scan, a new name, a fault, and a grounded plane (#4432).

use super::{
    FRAME, NEAR, accept, add_system, assert_near, click, click_space, execute, expect, fit_view,
    live_box, newest_plane, newest_point, open, own_planes, panel, preview_changes, row,
    unfold_system, wait_for,
};
use oblikovati_api::{
    types::WORK_PLANE_OFFSET,
    wire::{
        AttachPointCloudArgs, CreateWorkPlaneArgs, RenameFeatureArgs, SetFeatureSuppressedArgs,
        WorkPlaneInfo,
    },
};
use oblikovati_bdd::{
    BddWorld,
    steps::{
        camera_view::Space,
        part::shared::replace_part_field_text,
        shell::live_controls::{click_menu_row, expect_mark},
    },
};

const OFFSET: &str = "Work Plane: Offset from Plane";

/// A plane parallel to the XY plane, above the box.
fn add_plane(world: &BddWorld, base: &str, offset: &str) -> WorkPlaneInfo {
    let args = CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.to_string(),
        refs: Some(vec![base.into()]),
        offset: offset.into(),
        ..Default::default()
    };
    let client = world.client().expect("client");
    client
        .work_planes()
        .create(&args)
        .expect("workPlanes.create");
    newest_plane(world, "Work Plane")
}

fn planes_of_sketches(world: &BddWorld) -> Vec<String> {
    let client = world.client().expect("client");
    let sketches = client.sketch().list().expect("sketch.list");
    let sketches = sketches.sketches.unwrap_or_default().into_iter();
    sketches.map(|sketch| sketch.plane).collect()
}

/// Start 2D Sketch, then click `place`; gives the plane of the new sketch.
fn sketch_at(world: &mut BddWorld, place: Space) -> String {
    let before = planes_of_sketches(world).len();
    execute(world, "Sketch.Create2D");
    click_space(world, place);
    wait_for(world, "Finish Sketch");
    let planes = planes_of_sketches(world);
    assert_eq!(planes.len(), before + 1, "{planes:?}");
    execute(world, "Sketch.Finish");
    planes.last().expect("the new sketch").clone()
}

#[test]
fn live_a_click_in_the_view_starts_a_sketch_on_a_work_plane() {
    let mut world = live_box();
    let plane = add_plane(&world, "origin/plane/xy", "60 mm");
    fit_view(&world);
    // A face wins over the area of a plane in front of it, thus click beside the box.
    let place = sketch_at(&mut world, [4.8, 0.5, 6.0]);
    let id = plane.ref_.trim_start_matches("plane/");
    assert!(place.contains(id), "{place:?}: expected {plane:?}");
    world.shutdown_app();
}

#[test]
fn live_a_click_in_the_view_starts_a_sketch_on_a_plane_of_a_system() {
    let mut world = live_box();
    add_system(&world);
    fit_view(&world);
    let place = sketch_at(&mut world, [FRAME[0] + 0.7, FRAME[1] + 0.7, FRAME[2]]);
    let planes = own_planes(&world);
    let names: Vec<_> = planes.iter().map(|plane| plane.name.as_str()).collect();
    assert!(names.contains(&"UCS1: XY Plane"), "{place:?}: {names:?}");
    world.shutdown_app();
}

/// The plane of the edited feature moves in the view before OK, and Cancel moves it back.
#[test]
fn live_an_edited_work_plane_shows_its_preview() {
    let mut world = live_box();
    add_plane(&world, "origin/plane/xy", "60 mm");
    fit_view(&world);
    let title = format!("Edit {OFFSET}");
    menu_of(&mut world, "Work Plane1");
    click_menu_row(&mut world, "Edit Feature");
    wait_for(&world, &title);
    // The place is on the plane at 75 mm, and beside the plane at 60 mm and the box.
    let place = [2.0, 2.0, 7.5];
    preview_changes(&mut world, place, |world| {
        replace_part_field_text(world, "Offset Distance", "75 mm");
        expect::field_value(world, "Offset Distance", "75 mm");
    });
    let saved = newest_plane(&world, "Work Plane");
    assert_near(saved.origin.as_deref(), [0.0, 0.0, 6.0]);
    accept(&mut world, &title);
    let saved = newest_plane(&world, "Work Plane");
    assert_near(saved.origin.as_deref(), [0.0, 0.0, 7.5]);
    world.shutdown_app();
}

fn menu_of(world: &mut BddWorld, name: &str) {
    let [left, top, width, height] = row(world, name);
    let middle = [left + width / 2, top + height / 2];
    world.right_click_at(middle).expect("right-click the row");
}

#[test]
fn live_a_work_point_is_on_a_point_of_a_laser_scan() {
    const SCANNED: Space = [1.0, 1.0, 6.0];
    let mut world = live_box();
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("scan.xyz");
    std::fs::write(&file, "10 10 60 255 0 0\n30 10 60 255 0 0\n").expect("the scan");
    let scan = AttachPointCloudArgs {
        name: "Scan".into(),
        full_file_name: file.to_string_lossy().into_owned(),
    };
    let client = world.client().expect("client");
    client.point_clouds().attach(&scan).expect("attach");
    fit_view(&world);
    open(
        &mut world,
        "WorkPoint.AtReference",
        "Work Point at Reference",
    );
    panel::press(&mut world, "Point or Vertex", "button");
    click_space(&mut world, SCANNED);
    expect::field_value(&world, "Point or Vertex", "1/1");
    accept(&mut world, "Work Point at Reference");
    assert_near(newest_point(&world).position.as_deref(), SCANNED);
    world.shutdown_app();
}

/// The area of the plane, and not only its border, shows the selection.
#[test]
fn live_a_selected_plane_of_a_system_is_filled_also_after_a_rename() {
    let mut world = live_box();
    let id = add_system(&world);
    fit_view(&world);
    unfold_system(&mut world);
    let inside = [FRAME[0] + 0.7, FRAME[1] + 0.4, FRAME[2]];
    preview_changes(&mut world, inside, |world| click(world, "XY Plane (UCS1)"));
    let new_name = RenameFeatureArgs {
        id,
        name: "Bracket".into(),
    };
    let client = world.client().expect("client");
    client
        .features()
        .rename(&new_name)
        .expect("features.rename");
    expect::browser_rows(&world, &["XY Plane (UCS1)"], false);
    preview_changes(&mut world, inside, |world| click(world, "X Axis (Bracket)"));
    open(&mut world, "WorkPlane.Offset", OFFSET);
    panel::press(&mut world, "Base Plane / Face", "button");
    click(&mut world, "XY Plane (Bracket)");
    expect::field_value(&world, "Base Plane / Face", "1/1");
    accept(&mut world, OFFSET);
    let plane = newest_plane(&world, "Work Plane");
    assert_near(plane.origin.as_deref(), [0.0, 0.0, FRAME[2] + 1.0]);
    world.shutdown_app();
}

/// A plane on the top face has no geometry when the box is suppressed.
#[test]
fn live_the_browser_tells_why_a_work_plane_has_a_fault() {
    let mut world = live_box();
    fit_view(&world);
    open(&mut world, "WorkPlane.Offset", OFFSET);
    panel::press(&mut world, "Base Plane / Face", "button");
    click_space(&mut world, [1.2, 2.6, 4.0]);
    expect::field_value(&world, "Base Plane / Face", "1/1");
    accept(&mut world, OFFSET);
    let client = world.client().expect("client");
    let tree = client.model().tree().expect("model.tree");
    let features = tree.features.unwrap_or_default();
    let suppressed = SetFeatureSuppressedArgs {
        id: features[0].id,
        suppressed: true,
    };
    let reply = client.features().set_suppressed(&suppressed);
    reply.expect("features.setSuppressed");
    let plane = newest_plane(&world, "Work Plane");
    assert!(!plane.healthy, "{plane:?}");
    click(&mut world, "Model Browser menu");
    click_menu_row(&mut world, "Display Preferences");
    click_menu_row(&mut world, "Show Extended Names");
    let shown = format!("Work Plane1 ({})", plane.reason);
    expect::browser_rows(&world, &[&shown], true);
    assert!(!shown.contains("FeatureId("), "{shown}");
    world.shutdown_app();
}

/// A grounded plane keeps its place when its source moves, and follows the source again after.
#[test]
fn live_a_grounded_work_plane_stays_when_its_source_moves() {
    let mut world = live_box();
    let base = add_plane(&world, "origin/plane/xy", "60 mm");
    let _ = add_plane(&world, &base.ref_, "10 mm");
    menu_of(&mut world, "Work Plane2");
    expect_mark(&world, "Grounded", false);
    click_menu_row(&mut world, "Grounded");
    move_base(&mut world, "80 mm");
    let height = |world: &BddWorld| {
        let plane = newest_plane(world, "Work Plane2");
        plane.origin.expect("a place")[2]
    };
    assert!((height(&world) - 7.0).abs() < NEAR, "{}", height(&world));
    menu_of(&mut world, "Work Plane2");
    expect_mark(&world, "Grounded", true);
    click_menu_row(&mut world, "Grounded");
    let deadline = std::time::Instant::now() + super::PATIENCE;
    while (height(&world) - 9.0).abs() > NEAR {
        assert!(std::time::Instant::now() < deadline, "{}", height(&world));
    }
    world.shutdown_app();
}

/// Change the offset of the first plane in its panel.
fn move_base(world: &mut BddWorld, offset: &str) {
    let title = format!("Edit {OFFSET}");
    menu_of(world, "Work Plane1");
    click_menu_row(world, "Edit Feature");
    wait_for(world, &title);
    replace_part_field_text(world, "Offset Distance", offset);
    expect::field_value(world, "Offset Distance", offset);
    accept(world, &title);
}
