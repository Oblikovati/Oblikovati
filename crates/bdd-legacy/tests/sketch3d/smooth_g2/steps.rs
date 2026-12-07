// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Smooth (G2) (`sketch3d/smooth-g2`).
use super::*;
use cucumber::{then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput};

fn run_y_where(world: &ApplicationWorld, pred: impl Fn(&str) -> bool, label: &str) -> f32 {
    world
        .frame
        .runs
        .iter()
        .find(|run| pred(&run.text))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| panic!("expected {label} in {:?}", world.frame.runs))
}

#[when("types \"Smooth (G2)\"")]
fn type_smooth_g2(world: &mut ApplicationWorld) {
    let events: Vec<_> = "Smooth (G2)"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the matching results appear under the \"Commands\" heading")]
fn matching_results_under_commands_heading(world: &mut ApplicationWorld) {
    let heading_y = run_y_where(
        world,
        |text| text == "Commands",
        "\"Commands\" heading",
    );
    let sketch3d_y = run_y_where(
        world,
        |text| text.contains("3DSketch>Constrain>Smooth(G2)"),
        "3D Sketch > Constrain > Smooth (G2)",
    );
    let sketch2d_y = run_y_where(
        world,
        |text| !text.contains("3DSketch") && text.contains("Sketch>Constrain>Smooth(G2)"),
        "Sketch > Constrain > Smooth (G2)",
    );
    assert!(
        heading_y < sketch3d_y && heading_y < sketch2d_y,
        "expected Commands heading ({heading_y}) above results ({sketch3d_y}, {sketch2d_y})"
    );
}

#[then("a result appears under \"3D Sketch > Constrain > Smooth (G2)\"")]
fn result_under_3d_sketch_smooth_g2(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>Constrain>Smooth(G2)")),
        "expected 3D Sketch > Constrain > Smooth (G2) in {:?}",
        world.frame.runs
    );
}

#[then("another result appears under \"Sketch > Constrain > Smooth (G2)\"")]
fn result_under_2d_sketch_smooth_g2(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| !run.text.contains("3DSketch")
                && run.text.contains("Sketch>Constrain>Smooth(G2)")),
        "expected Sketch > Constrain > Smooth (G2) in {:?}",
        world.frame.runs
    );
}
