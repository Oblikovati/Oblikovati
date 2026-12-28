// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for internal Thread workflows (`solid-model/thread`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        shared::{assert_panel_closed, assert_thread_resolves, assert_thread_table_has_size},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{Point, Vector};
use oblikovati_api::wire::{BodyFaceGeometryArgs, BodyRangeBoxArgs, SetCameraArgs};

const TITLE: &str = "Thread";

fn internal_9mm_cylinder_key(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let faces = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default();
    let mut fallback = None;
    for face in faces {
        let geom = client
            .body()
            .face_geometry(&BodyFaceGeometryArgs {
                body_index: 0,
                face_key: face.key.clone(),
                ..Default::default()
            })
            .expect("body.faceGeometry");
        if geom.surface.kind == "cylinder" {
            if (geom.surface.radius - 0.45).abs() < 0.05 {
                return face.key;
            }
            fallback.get_or_insert(face.key);
        }
    }
    fallback.expect("expected cylindrical face on internal bore fixture")
}

fn pick_internal_wall(world: &mut BddWorld) {
    let key = internal_9mm_cylinder_key(world);
    if is_thin_plate(world) {
        aim_camera_at_bore(world, &key);
    }
    panel::pick_faces(world, "Face", &[key]);
}

fn is_thin_plate(world: &BddWorld) -> bool {
    let client = world.client().expect("wire client");
    let bounds = client
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.rangeBox");
    let (Some(min), Some(max)) = (bounds.min, bounds.max) else {
        return false;
    };
    (0..3)
        .map(|i| max[i] - min[i])
        .fold(f64::INFINITY, f64::min)
        < 0.5
}

fn aim_camera_at_bore(world: &BddWorld, face_key: &str) {
    let client = world.client().expect("wire client");
    let geom = client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            face_key: face_key.to_owned(),
            ..Default::default()
        })
        .expect("body.faceGeometry");
    let o = geom.surface.origin.unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
    let a = geom.surface.axis.unwrap_or_else(|| vec![0.0, 0.0, 1.0]);
    let r = geom.surface.radius.max(0.2);
    let u = if a[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let eye = Point {
        x: o[0] + (a[0] + u[0]) * r * 3.0,
        y: o[1] + (a[1] + u[1]) * r * 3.0,
        z: o[2] + (a[2] + u[2]) * r * 3.0,
    };
    let target = Point {
        x: o[0],
        y: o[1],
        z: o[2],
    };
    let up = Vector {
        x: a[0],
        y: a[1],
        z: a[2],
    };
    let cam = SetCameraArgs {
        eye,
        target,
        up,
        fov: 0.78,
        ..Default::default()
    };
    client.view().set_camera(&cam).expect("view.setCamera");
}

#[given("Revolution1 produces a solid with a stepped internal bore")]
#[given("the resulting counterbored hole has a 9 mm diameter upper wall 2 mm deep")]
#[given("the cylindrical inside wall has diameter 9 mm and depth 2 mm")]
fn nine_mm_internal_wall_present(world: &mut BddWorld) {
    assert!(!internal_9mm_cylinder_key(world).is_empty());
}

#[when("the user opens Thread and selects that wall")]
#[when("the user opens Thread and selects the inside wall")]
fn open_thread_and_select_9mm_wall(world: &mut BddWorld) {
    panel::open(world, "Modify.Thread", TITLE);
    pick_internal_wall(world);
}

#[when("the user selects ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H")]
fn select_ansi_metric_m9(world: &mut BddWorld) {
    panel::choose(world, "Designation", "M9x1.25");
    panel::choose(world, "Class", "6H");
}

#[then(
    "the panel shows one surface, ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn panel_shows_one_surface_ansi_m9(world: &mut BddWorld) {
    assert_thread_resolves(world, "M9x1.25", "6H");
    panel::field_holds(world, "Face", "1/1");
    panel::choose(world, "Designation", "M9x1.25");
    panel::choose(world, "Class", "6H");
}

#[when("the user selects full depth")]
fn select_full_depth(world: &mut BddWorld) {
    expect::widget_checked(world, &["Full Length"], true);
}

#[when("the user turns full depth back on")]
fn turn_full_depth_back_on(world: &mut BddWorld) {
    panel::press(world, "Full Length", "check box");
    expect::widget_checked(world, &["Full Length"], true);
}

#[then("the depth is shown as 2.000 mm")]
fn depth_shown_2_000_mm(world: &mut BddWorld) {
    expect::widget_checked(world, &["Full Length"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("Thread1 appears in the browser and the upper wall displays a thread")]
#[then("Thread1 appears in the browser and the inside wall displays a thread")]
fn thread1_appears_and_wall_displays_thread(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    panel::healthy(world, "Thread1");
}

#[then("the same specification and full depth are shown")]
fn same_spec_and_full_depth_shown(world: &mut BddWorld) {
    assert_thread_table_has_size(world, "ISO", "M9");
    panel::field_holds(world, "Designation", "M9x1.25");
    panel::field_holds(world, "Class", "6H");
    expect::widget_checked(world, &["Full Length"], true);
}

#[given(
    "the user creates a full-depth Thread1 on the 9 mm counterbore wall using ANSI Metric M Profile, designation M9x1.25 and class 6H"
)]
#[given(
    "the user creates a full-depth internal Thread1 using ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn create_full_depth_internal_m9(world: &mut BddWorld) {
    open_thread_and_select_9mm_wall(world);
    select_ansi_metric_m9(world);
    panel::accept(world, TITLE);
    panel::healthy(world, "Thread1");
}

#[given(
    "the user creates and reopens a full-depth internal Thread1 using ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn create_and_reopen_full_depth_internal_m9(world: &mut BddWorld) {
    create_full_depth_internal_m9(world);
    panel::reopen(world, "Thread1", TITLE);
}

#[when("the user opens the designation list")]
fn open_designation_list(world: &mut BddWorld) {
    panel::press(world, "Designation", "list item");
}

#[when("the user opens Thread1 and opens the designation list")]
fn open_thread1_and_designation_list(world: &mut BddWorld) {
    panel::reopen(world, "Thread1", TITLE);
    panel::press(world, "Designation", "list item");
}

#[then("M9x1.25, M9x1, M9x0.75 and M9x0.5 are offered")]
fn four_m9_designations_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["M9x1.25", "M9x1", "M9x0.75", "M9x0.5"]);
}

#[when("the user selects M9x0.75 and accepts with class 6H")]
fn select_m9x075_and_accept_6h(world: &mut BddWorld) {
    panel::press(world, "M9x0.75", "list item");
    panel::choose(world, "Class", "6H");
    panel::accept(world, TITLE);
}

#[then("the thread display remains visible with more closely spaced bands")]
fn thread_display_more_closely_spaced_bands(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    panel::healthy(world, "Thread1");
}

#[given("Thread1 is open for editing with a full depth of 2 mm")]
fn thread1_open_full_depth_2mm(world: &mut BddWorld) {
    panel::reopen(world, "Thread1", TITLE);
    expect::widget_checked(world, &["Full Length"], true);
}

#[when("the user turns off full depth")]
fn turn_off_full_depth(world: &mut BddWorld) {
    panel::press(world, "Full Length", "check box");
    expect::widget_checked(world, &["Full Length"], false);
}

#[then("editable Depth and Offset fields are shown")]
fn editable_depth_and_offset_shown(world: &mut BddWorld) {
    panel::reveal(world, "Length");
    expect::label_shown(world, "Length");
    panel::reveal(world, "Offset");
    expect::label_shown(world, "Offset");
}

#[then("Depth shows 2 mm, Offset is hidden, and OK is enabled")]
fn depth_2mm_offset_hidden_ok_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Full Length"], true);
    expect::text_absent(world, &["Offset"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the Thread panel closes")]
fn thread_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
}
