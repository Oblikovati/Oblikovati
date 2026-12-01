// SPDX-License-Identifier: GPL-2.0-only
//! Common acceptance and help steps for Part Create properties.
use super::*;

#[then("OK and Help are available")]
fn help_and_ok(world: &mut ApplicationWorld) {
    let tool = active_tool();
    assert!(world.run_is_enabled("OK"));
    assert!(world.run_is_enabled("Help"));
    click_button(world, tool, "Help");
    let expected = if tool == "Loft" {
        "Selecteachprofileorpoint"
    } else {
        "Startthepath"
    };
    assert!(super::super::world::squeezed(&world.window_text(tool)).contains(expected));
}

#[when("OK is clicked")]
pub(super) fn accept(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry("Rectangular Pattern").is_some() {
        click_button(world, "Rectangular Pattern", "OK");
        world.pump(Vec::new());
        return;
    }
    if world.state().sketch_circular_pattern.is_some() {
        click_button(world, "Circular Pattern###sketch-circular-pattern", "OK");
        return;
    }
    if super::super::diagnostics::window_geometry("Edit Dimension Value").is_some() {
        world.click_text("OK");
        world.pump(Vec::new());
        return;
    }
    click_button(world, active_tool(), "OK");
    world.pump(Vec::new());
}

fn click_button(world: &mut ApplicationWorld, tool: &str, label: &str) {
    let pixel =
        super::super::diagnostics::pointer_pixels(world.run_in_window(tool, label).center());
    world.click(pixel);
    world.pump(Vec::new());
}

fn active_tool() -> &'static str {
    [
        "Extrude",
        "Loft",
        "Sweep",
        "Revolution",
        "Replace Face",
        "Fit Mesh Face",
        "Copy Object",
        "Create iMate",
        "Punch Placement Sketch",
        "Add Distance",
        "Match Edge",
        "Make Uniform",
        "Align Form",
        "Freeform Mirror",
    ]
    .into_iter()
    .find(|tool| super::super::diagnostics::window_geometry(tool).is_some())
    .expect("expected a Part Create properties window")
}
