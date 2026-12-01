// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD step definitions for `features/sketch/insert-block`.
mod edit_and_measure;

use super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportKey, ViewportNavigation, ViewportPhysicalKey};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct InsertBlockMemory {
    pub last_placement_point: Option<[f64; 2]>,
    pub unlinked_before: Option<(usize, usize)>,
}

thread_local! {
    pub(super) static MEM: RefCell<InsertBlockMemory> =
        RefCell::new(InsertBlockMemory::default());
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.35 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn invoke_place_block(world: &mut ApplicationWorld, name: &str) {
    let row = world.run(name).center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.click_text("Place Block");
    world.pump(Vec::new());
}

pub(super) fn block_instances(
    world: &mut ApplicationWorld,
) -> Vec<oblikovati_model::document_sketch::SketchBlockInstance> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch")
        .block_instances()
        .to_vec()
}

pub(super) fn block_definition_geometry(
    world: &mut ApplicationWorld,
    name: &str,
) -> oblikovati_model::sketch::Sketch2D {
    let doc = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session")
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|d| d.name() == name)
        .unwrap_or_else(|| panic!("expected block definition {name:?}"))
        .geometry()
        .clone()
}

#[given(
    regex = r#"^a disposable copy of the native fixture "(fixtures/cad/insert-block-native/[^"]+\.opd)" is open with Sketch3 being edited$"#
)]
fn given_insert_block_fixture(world: &mut ApplicationWorld, relative: String) {
    let source = scenario_root().join(&relative);
    let file_name = source
        .file_name()
        .expect("fixture filename")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy {source:?} -> {dest:?}: {err}"));
    MEM.with(|slot| *slot.borrow_mut() = InsertBlockMemory::default());
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch3")
            .unwrap_or_else(|| panic!("expected Sketch3 in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit Sketch3 in {relative}: {err}"));
    world.pump(Vec::new());
    fit_view(world);
    world.remember_edited_sketch(Vec::new());
}

#[given(
    "Block1 contains the reconstructed rectangle and inner circle with its local origin at the bottom-right corner"
)]
fn given_block1_rectangle_and_circle(world: &mut ApplicationWorld) {
    let geom = block_definition_geometry(world, "Block1");
    assert_eq!(
        geom.lines().len(),
        4,
        "expected 4 rectangle lines in Block1"
    );
    assert_eq!(geom.circles().len(), 1, "expected 1 inner circle in Block1");
    let has_origin_corner = geom
        .points()
        .iter()
        .any(|p| p.position[0].abs() < 1e-6 && p.position[1].abs() < 1e-6);
    assert!(
        has_origin_corner,
        "expected Block1 bottom-right corner at local origin (0, 0)"
    );
}

#[given("no Block1 instances are placed")]
fn given_no_block1_instances(world: &mut ApplicationWorld) {
    assert!(
        block_instances(world).is_empty(),
        "expected zero initial Block1 instances"
    );
}

#[when("the user choose Place Block from Block1's definition context menu")]
fn when_choose_place_block(world: &mut ApplicationWorld) {
    invoke_place_block(world, "Block1");
}

#[then("placement starts without a dialog")]
fn then_placement_starts_without_dialog(world: &mut ApplicationWorld) {
    assert!(
        !world.state().sketch_at_ready,
        "expected Place Block tool to be active"
    );
    assert!(
        world.state().sketch_block_placement.is_some(),
        "expected active block placement status"
    );
    assert!(
        diagnostics::window_geometry("Create Block").is_none(),
        "expected no modal/floating placement dialog"
    );
}

#[when("the user choose a location in the active sketch")]
fn when_choose_location_in_active_sketch(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let pixel = [1050, 540];
    let expected = world
        .app()
        .window
        .sketch_point(pixel, edit.plane)
        .unwrap()
        .expect("sketch point for click");
    MEM.with(|slot| slot.borrow_mut().last_placement_point = Some(expected));
    world.click(pixel);
    world.pump(Vec::new());
}

#[then("a new Block1 instance appears at that location")]
fn then_new_block1_instance_appears(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    let instances = block_instances(world);
    assert_eq!(instances.len(), 1);
    let expected = MEM.with(|slot| slot.borrow().last_placement_point).unwrap();
    let actual = instances[0].position();
    assert!(
        (actual[0] - expected[0]).abs() < 1e-6 && (actual[1] - expected[1]).abs() < 1e-6,
        "expected instance at {expected:?}, got {actual:?}"
    );
}

#[then("the configured bottom-right insertion corner follows the placement click")]
fn then_bottom_right_corner_follows_click(world: &mut ApplicationWorld) {
    let instance = block_instances(world).into_iter().next().unwrap();
    let geom = block_definition_geometry(world, "Block1");
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    for line in geom.lines() {
        for pid in line.endpoints {
            let sketch_pt = instance
                .to_sketch(geom.point(pid).unwrap().position)
                .unwrap();
            max_x = max_x.max(sketch_pt[0]);
            min_y = min_y.min(sketch_pt[1]);
        }
    }
    let click = MEM.with(|slot| slot.borrow().last_placement_point).unwrap();
    assert!(
        (max_x - click[0]).abs() < 1e-6 && (min_y - click[1]).abs() < 1e-6,
        "expected bottom-right corner ({max_x}, {min_y}) to match click {click:?}"
    );
}

#[then("the rectangle and inner circle are targeted as one instance")]
fn then_rectangle_and_circle_targeted_as_one(world: &mut ApplicationWorld) {
    world.escape();
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let instance = block_instances(world).into_iter().next().unwrap();
    let geom = block_definition_geometry(world, "Block1");
    let line = &geom.lines()[0];
    let p0 = instance
        .to_sketch(geom.point(line.endpoints[0]).unwrap().position)
        .unwrap();
    let p1 = instance
        .to_sketch(geom.point(line.endpoints[1]).unwrap().position)
        .unwrap();
    let edge_mid = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0];
    let edge_px = world
        .app()
        .window
        .sketch_pixel(edit.plane, edge_mid)
        .unwrap();
    world.click(edge_px);
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, instance.id())],
        "expected clicking rectangle edge to select the block instance"
    );
    let circle = &geom.circles()[0];
    let center = geom.point(circle.center).unwrap().position;
    let rim = instance
        .to_sketch([center[0] + circle.radius, center[1]])
        .unwrap();
    let rim_px = world.app().window.sketch_pixel(edit.plane, rim).unwrap();
    world.click(rim_px);
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, instance.id())],
        "expected clicking inner circle to select the same block instance"
    );
}

#[when("the user choose Place Block and choose two distinct insertion locations")]
fn when_place_two_instances(world: &mut ApplicationWorld) {
    invoke_place_block(world, "Block1");
    world.click([1000, 520]);
    world.pump(Vec::new());
    world.click([1140, 580]);
    world.pump(Vec::new());
}

#[then("two separately named instances appear")]
fn then_two_separately_named_instances(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    world.expect_text("Block1:2");
    assert_eq!(block_instances(world).len(), 2);
}

#[then("both contain the definition geometry")]
fn then_both_contain_definition_geometry(world: &mut ApplicationWorld) {
    let instances = block_instances(world);
    assert_eq!(instances.len(), 2);
    for inst in &instances {
        assert_eq!(inst.definition(), "Block1");
    }
    let geom = block_definition_geometry(world, "Block1");
    assert_eq!((geom.lines().len(), geom.circles().len()), (4, 1));
}

#[then("repeated placement ends and both instances remain")]
fn then_repeated_placement_ends_both_remain(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert!(world.state().sketch_block_placement.is_none());
    assert_eq!(block_instances(world).len(), 2);
}

#[when("the user invoke insertion of Block1")]
fn when_invoke_insertion_of_block1(world: &mut ApplicationWorld) {
    invoke_place_block(world, "Block1");
}

#[when("the user press Escape before placing an instance")]
fn when_press_escape_before_placing(world: &mut ApplicationWorld) {
    world.escape();
}

#[then("no new instance appears in the active sketch")]
fn then_no_new_instance_appears(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert!(block_instances(world).is_empty());
    world.expect_no_text("Block1:1");
}

#[when("the user place two instances of Block1 in one command and press Escape")]
fn when_place_two_and_escape(world: &mut ApplicationWorld) {
    when_place_two_instances(world);
    world.escape();
}

#[then("two separately named instances appear and placement has ended")]
fn then_two_instances_and_ended(world: &mut ApplicationWorld) {
    then_two_separately_named_instances(world);
    assert!(world.state().sketch_at_ready);
}

#[when("the user undo the second placement")]
fn when_undo_second_placement(world: &mut ApplicationWorld) {
    world.command_key(ViewportPhysicalKey::Z, ViewportKey::Undo);
    world.pump(Vec::new());
}

#[then("the second instance disappears while the first remains")]
fn then_second_disappears_first_remains(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    world.expect_no_text("Block1:2");
    assert_eq!(block_instances(world).len(), 1);
}

#[then("the second instance returns")]
fn then_second_instance_returns(world: &mut ApplicationWorld) {
    world.expect_text("Block1:1");
    world.expect_text("Block1:2");
    assert_eq!(block_instances(world).len(), 2);
}
