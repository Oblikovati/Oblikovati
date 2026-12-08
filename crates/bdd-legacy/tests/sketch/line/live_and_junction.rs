// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `line-live-01` and `Start another planar line at an existing T-junction`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchEntityId};
use std::cell::RefCell;

thread_local! {
    static JUNCTION_PT: RefCell<Option<(SketchEntityId, [f64; 2])>> = const { RefCell::new(None) };
}

fn find_t_junction(world: &mut ApplicationWorld) -> (SketchEntityId, [f64; 2]) {
    let geometry = world.edited_geometry();
    for constraint in geometry.constraints() {
        if let PlanarConstraint::PointOnLine { point, .. } = constraint.relation {
            let pos = geometry
                .point(point)
                .expect("junction point in geometry")
                .position;
            return (point, pos);
        }
    }
    panic!("expected a PointOnLine T-junction in the sketch");
}

// line-live-01
#[given(
    "\"fixtures/cad/sketch-line/viewport-source.opd\" is open with its isolated 13.854 mm source line visible"
)]
fn open_viewport_source_live(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/sketch-line/viewport-source.opd");
    let copy = world.scratch_folder().join("viewport-source.opd");
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|err| panic!("copy {source:?} -> {copy:?}: {err}"));
    world.open_fixture(&copy);
    world.pump(Vec::new());
    let row = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected Sketch1 browser row")
        .center();
    world.double_click(diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(world.edited_geometry().lines().len(), 1);
    world.expect_ready();
}

#[then("the new segment appears in the sketch")]
fn new_segment_appears(world: &mut ApplicationWorld) {
    assert!(
        world.edited_geometry().lines().len() >= 2,
        "expected new segment in sketch, got {} lines",
        world.edited_geometry().lines().len()
    );
}

#[then("Line continues from the accepted endpoint")]
fn line_continues_from_endpoint(world: &mut ApplicationWorld) {
    world.expect_status("Select end of line");
}

// Start another planar line at an existing T-junction
#[given("the existing branch starts at an interior point of the rectangle edge")]
fn existing_branch_at_interior(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 5);
    let junction = find_t_junction(world);
    JUNCTION_PT.with(|slot| *slot.borrow_mut() = Some(junction));
}

#[then("the pending line starts at the junction and dynamic length and angle inputs are visible")]
fn pending_line_at_junction_with_hud(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_at_ready);
    world.expect_status("Select end of line");
    let (_, pos) = JUNCTION_PT.with(|slot| slot.borrow().expect("recorded junction"));
    let target = world.sketch_pixel_of([pos[0] + 2.0, pos[1] + 2.0]);
    world.hover(target);
    world.pump(Vec::new());
    assert!(
        !world.window_text("##sketch-hud").is_empty(),
        "expected dynamic length and angle inputs visible"
    );
}

#[when("the user clicks a distinct second point and presses Escape")]
fn click_distinct_second_point_and_escape(world: &mut ApplicationWorld) {
    let (_, pos) = JUNCTION_PT.with(|slot| slot.borrow().expect("recorded junction"));
    let target = world.sketch_pixel_of([pos[0] + 2.0, pos[1] + 2.0]);
    world.sketch_click(target);
    world.escape();
    world.pump(Vec::new());
}

#[then("a second accepted branch line extends from the junction")]
fn second_branch_extends_from_junction(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(
        world.edited_geometry().lines().len(),
        6,
        "expected 4 rectangle edges + 2 branch lines"
    );
}

#[then("both branch lines share the same junction sketch point")]
fn both_branches_share_junction(world: &mut ApplicationWorld) {
    let (junction_id, _) = JUNCTION_PT.with(|slot| slot.borrow().expect("recorded junction"));
    let geometry = world.edited_geometry();
    let incident = geometry
        .lines()
        .iter()
        .filter(|line| line.endpoints.contains(&junction_id))
        .count();
    assert_eq!(
        incident, 2,
        "expected both branch lines to share junction point {junction_id:?}, found {incident}"
    );
}

#[then("the existing geometry remains in place")]
fn existing_geometry_remains(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().lines().len() >= 6);
}
