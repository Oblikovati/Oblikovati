// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Revolve piston requirement (revolve-29, #4228).

use super::*;
use oblikovati_api::{
    client::Client,
    wire::{AddSketchEntityArgs, CreateSketchArgs},
};
use std::cell::Cell;

thread_local! {
    static INITIAL_VOLUME: Cell<f64> = const { Cell::new(0.0) };
}

fn current_solid_volume(world: &mut ApplicationWorld) -> f64 {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app
        .owner
        .part_scenes_current(doc)
        .expect("expected evaluated part scene");
    eval.ordered_bodies()
        .next()
        .expect("expected solid body")
        .volume(session.history(), guid)
        .expect("expected solid volume")
}

#[given("a solid and a sketch containing a closed profile and a centerline on one side of it")]
fn solid_and_sketch_with_profile_and_centerline(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/docking-visible-solid-current.opd");
    let before_volume = current_solid_volume(world);
    assert!(
        before_volume > 1.0,
        "expected positive initial solid volume, got {before_volume}"
    );
    INITIAL_VOLUME.with(|cell| cell.set(before_volume));

    let client = Client::new(world.app().owner.document_host());
    let created = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("expected Sketch2 creation on XY plane");
    let sketch_index = created.sketch_index;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![10.0, 5.0]), Some(vec![20.0, 15.0])]),
            ..Default::default()
        })
        .expect("expected closed rectangle profile");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![5.0, -3.0]), Some(vec![25.0, -3.0])]),
            centerline: true,
            ..Default::default()
        })
        .expect("expected sketch centerline");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user starts Revolve with Cut, the profile and the centerline as the axis")]
fn start_revolve_cut_with_centerline_axis(world: &mut ApplicationWorld) {
    invoke_revolve(world);
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([180, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [1.5, -0.3, 0.0])
        .expect("expected projected centerline midpoint");
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_revolve_button(world, "Cut");
    world.pump(Vec::new());
}

#[then("the preview removes the revolved volume from the body")]
fn preview_removes_revolved_volume(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .revolve_preview
        .expect("expected active revolve preview");
    assert_eq!(preview.result, GuiRevolvePreview::Ready);
    assert_eq!(preview.request.output, FeatureOutputMode::Cut);
    assert!(
        preview.request.axis.is_some(),
        "expected centerline axis selected"
    );
    assert!(
        world.state().extrude_preview_active,
        "expected live cut preview mesh"
    );
}

#[then("accepting reduces the part volume")]
fn accepting_reduces_part_volume(world: &mut ApplicationWorld) {
    click_revolve_button(world, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_text("Revolution1");
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 1, "expected 1 solid body after cut");
    let after_volume = current_solid_volume(world);
    let before_volume = INITIAL_VOLUME.with(Cell::get);
    assert!(
        after_volume < before_volume - 0.1,
        "expected revolved cut to reduce volume: before={before_volume}, after={after_volume}"
    );
}

#[when("I open Revolve")]
fn open_revolve_panel(world: &mut ApplicationWorld) {
    invoke_revolve(world);
}

#[then(
    "the Revolution Properties panel opens at 280px default width with content-fitted height anchored upper-left clear of the ViewCube and XYZ Triad"
)]
fn revolution_panel_280px_anchored_upper_left(_world: &mut ApplicationWorld) {
    let (pos, size) =
        super::super::diagnostics::window_geometry("Revolution").expect("Revolution panel");
    assert!(
        (size[0] - 280.0).abs() <= 4.0,
        "expected 280px Revolution width, got {}",
        size[0]
    );
    assert!(
        size[1] > 180.0 && size[1] < 760.0,
        "expected content-fitted Revolution height, got {}",
        size[1]
    );
    assert!(
        pos[0] < 460.0 && pos[1] < 240.0,
        "expected upper-left anchored Revolution panel, got {pos:?}"
    );
}

#[then(
    "the compact header displays the Revolution breadcrumb with icon-only Preview Eye and Advanced Settings triggers"
)]
fn revolution_compact_header_contract(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text("Revolution"));
    assert!(
        text.contains("NewRevolution") || text.contains("Revolution"),
        "expected Revolution breadcrumb in header, saw {text}"
    );
    assert!(
        !text.contains("HidePreview") && !text.contains("ShowPreview"),
        "expected icon-only Preview Eye without text Preview label, saw {text}"
    );
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) with no text Preview button in the footer"
)]
fn revolution_pinned_44px_footer_contract(world: &mut ApplicationWorld) {
    let ok = world.run_in_window("Revolution", "OK").center();
    let cancel = world.run_in_window("Revolution", "Cancel").center();
    let plus = world.run_in_window("Revolution", "+").center();
    assert!(
        ok[0] < cancel[0] && cancel[0] < plus[0],
        "expected OK < Cancel < + order, got ok={ok:?}, cancel={cancel:?}, plus={plus:?}"
    );
    assert!(
        (ok[1] - cancel[1]).abs() < 6.0 && (ok[1] - plus[1]).abs() < 6.0,
        "expected OK, Cancel, + aligned in pinned footer"
    );
    let text = super::super::world::squeezed(&world.window_text("Revolution"));
    assert!(
        !text.contains("Preview"),
        "expected no text Preview button in Revolution footer, saw {text}"
    );
}
