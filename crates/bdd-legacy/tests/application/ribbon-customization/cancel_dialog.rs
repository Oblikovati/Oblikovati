// SPDX-License-Identifier: GPL-2.0-only
//! Route cancellation to the visible dialog.
use super::*;

#[when("the user clicks \"Cancel\"")]
#[when("the user clicks Cancel")]
#[when("the user clicks Cancel without applying the changes")]
pub(super) fn cancel_customization(world: &mut ApplicationWorld) {
    if super::super::sketch3d_intersection_curve::handle_cancel(world) {
        return;
    }
    for title in [
        "Move could not be completed",
        "Silhouette Curve Update Error",
        "Create Silhouette Curve",
        "Helical Curve",
    ] {
        if diagnostics::window_geometry(title).is_some() {
            let at = diagnostics::pointer_pixels(world.run_in_window(title, "Cancel").center());
            world.click(at);
            world.pump(Vec::new());
            world.pump(Vec::new());
            return;
        }
    }
    if world
        .state()
        .spatial_line
        .as_ref()
        .is_some_and(|l| l.curve_on_face.duplicate_error)
    {
        use oblikovati_viewport::{
            ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers,
        };
        let at = diagnostics::pointer_pixels(
            world
                .run_in_window("Create Curve on Face", "Cancel")
                .center(),
        );
        let modifiers = ViewportModifiers::default();
        let motion = ViewportEvent::Input(ViewportInput::Motion {
            position: at,
            modifiers,
        });
        world.pump(vec![
            motion,
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position: at,
                modifiers,
            }),
        ]);
        world.pump(vec![
            motion,
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position: at,
                modifiers,
            }),
        ]);
        world.pump(Vec::new());
        return;
    }
    if world.state().sketch_text.is_some() {
        let at = world.run_in_window("Format Text", "Cancel").center();
        super::super::x11_input::click(diagnostics::pointer_pixels(at));
        world.pump(Vec::new());
        return;
    }
    if world.state().constraint_dialog.is_some() {
        use oblikovati_viewport::{
            ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers,
        };
        let at = diagnostics::pointer_pixels(
            world.run_in_window("Create Constraint", "Cancel").center(),
        );
        let motion = ViewportEvent::Input(ViewportInput::Motion {
            position: at,
            modifiers: ViewportModifiers::default(),
        });
        let press = ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: at,
            modifiers: ViewportModifiers::default(),
        });
        let release = ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: at,
            modifiers: ViewportModifiers::default(),
        });
        world.pump(vec![motion, press]);
        world.pump(vec![motion, release]);
        world.pump(Vec::new());
        return;
    }
    for title in [
        "Import Customization Settings",
        "Export Customization Settings",
        "Geometry Properties",
        "Feature Properties",
        "Incremental View Rotate",
        "Navigation Wheel Options",
        "Save Search",
        "Open Search",
        "Extrude",
        "Revolution",
        "Chamfer",
        "Fit Mesh Face",
        "Derived Part",
        "Import",
        "Unwrap",
        "Mark",
        "Finish",
        "Simplify",
        "Trim Surface",
        "Sculpt",
        "Box",
        "Sphere",
        "Cylinder",
        "Torus",
        "Quadball",
        "Plane",
        "Edit Form",
        "Crease",
        "Uncrease",
        "Thicken",
        "Bridge",
        "Convert to Freeform",
        "Merge Edge",
        "Insert Edge",
        "Symmetry",
        "Flatten",
        "Subdivide",
        "Weld Vertices",
        "Make Uniform",
        "Align Form",
        "Freeform Mirror",
        "Create Line",
        "Create Spline",
        "Project Curve to Surface",
    ] {
        if let Some((position, size)) = diagnostics::window_geometry(title) {
            let center = world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| {
                    let point = run.center();
                    run.text == "Cancel"
                        && (0..2).all(|axis| {
                            point[axis] >= position[axis]
                                && point[axis] <= position[axis] + size[axis]
                        })
                })
                .expect("expected the dialog's Cancel button")
                .center();
            world.click(diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            return;
        }
    }
    click_in_customize(world, "Cancel");
}

#[test]
fn cancel_keeps_customization_after_closing_import_picker() {
    let mut world = ApplicationWorld::new();
    world.add_part();
    open_tools_customization(&mut world);
    stage_sketch_visibility(&mut world);
    click_in_customize(&mut world, "Import");
    assert!(diagnostics::window_geometry("Import Customization Settings").is_some());
    cancel_customization(&mut world);
    assert!(diagnostics::window_geometry("Import Customization Settings").is_none());
    assert!(world.window_text("Customize").contains("Part|Tools*"));
    cancel_customization(&mut world);
    assert!(diagnostics::window_geometry("Customize").is_none());
    world.expect_no_text("User Commands");
    world.close();
}
