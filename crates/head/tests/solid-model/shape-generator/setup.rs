// SPDX-License-Identifier: GPL-2.0-only
//! Shared live Wayland BDD helpers for Shape Generator scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{GuiAuthoringContext, GuiShapeGeneratorAction, GuiShellAction};
use oblikovati_viewport::ViewportPhysicalKey;
use std::path::PathBuf;

pub(super) const SETTINGS_WIN: &str = "Shape Generator Settings";
pub(super) const PRESERVE_WIN: &str = "Preserve Region";
pub(super) const SYMMETRY_WIN: &str = "Symmetry Plane";
pub(super) const MESH_WIN: &str = "Mesh Settings";
pub(super) const FIXED_WIN: &str = "Fixed Constraint";
pub(super) const FRICTIONLESS_WIN: &str = "Frictionless Constraint";
pub(super) const PIN_WIN: &str = "Pin Constraint";
pub(super) const FORCE_WIN: &str = "Force";
pub(super) const PRESSURE_WIN: &str = "Pressure";
pub(super) const GRAVITY_WIN: &str = "Gravity";
pub(super) const MOMENT_WIN: &str = "Moment";
pub(super) const BEARING_WIN: &str = "Bearing Load";
pub(super) const GENERATE_WIN: &str = "Generate Shape";
pub(super) const PROMOTE_WIN: &str = "Promote Shape";
pub(super) const REPORT_WIN: &str = "Report";

pub(super) fn open_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("part.opd");
    let path = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &path).unwrap_or_else(|e| panic!("copy {}: {e}", source.display()));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn enter_shape_generator_and_ack(world: &mut ApplicationWorld) {
    if world.state().authoring == GuiAuthoringContext::ShapeGenerator {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "ShapeGenerator") {
        let center = world.run("ShapeGenerator").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else if world.frame.runs.iter().any(|r| r.text == "Explore") {
        let panel = world.run("Explore").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("ShapeGenerator").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        dispatch_sg(world, GuiShapeGeneratorAction::EnterEnvironment);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    if world
        .state()
        .shape_generator
        .as_ref()
        .is_some_and(|sg| sg.intro_open)
    {
        if super::super::super::diagnostics::window_geometry("Shape Generator").is_some() {
            click_win(world, "Shape Generator", "OK");
        } else {
            dispatch_sg(world, GuiShapeGeneratorAction::AcknowledgeIntro);
        }
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::ShapeGenerator,
        "expected ShapeGenerator authoring context"
    );
}

pub(super) fn dispatch_sg(world: &mut ApplicationWorld, action: GuiShapeGeneratorAction) {
    let _ = world.app().owner.shape_generator_from_gui(action.clone());
    let _ = action;
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_ribbon_or_open(
    world: &mut ApplicationWorld,
    button_run: &str,
    fallback_panel: &str,
    window: &str,
) {
    if world.frame.runs.iter().any(|r| r.text == button_run) {
        let center = world.run(button_run).center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
    } else if world.frame.runs.iter().any(|r| r.text == fallback_panel) {
        let panel = world.run(fallback_panel).center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        if world.frame.runs.iter().any(|r| r.text == button_run) {
            let center = world.run(button_run).center();
            world.click(super::super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    if !window.is_empty() {
        assert!(
            super::super::super::diagnostics::window_geometry(window).is_some(),
            "expected window {window} to open, saw {}",
            world.text()
        );
    }
}

pub(super) fn click_win(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    let pos = super::super::super::diagnostics::pointer_pixels(center);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: pos,
            modifiers: Default::default(),
        },
    )]);
    world.click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_input_in_window(
    world: &mut ApplicationWorld,
    window: &str,
    label: &str,
    value: &str,
) {
    let squeezed = super::super::super::world::squeezed(label);
    let lbl = world.run_in_window(window, &squeezed).clone();
    let (origin, _) = super::super::super::diagnostics::window_geometry(window).unwrap();
    let field =
        super::super::super::diagnostics::pointer_pixels([origin[0] + 56.0, lbl.center()[1]]);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_ray(world: &mut ApplicationWorld, line: [[f64; 3]; 2]) {
    let doc = world.state().document.unwrap();
    let _ = world.app().owner.click_model_from_gui(doc, line);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

/// Top planar face of `body-properties-start.opd` ([-4..0, -2.5..0, 0..2.0]).
pub(super) fn pick_top_face(world: &mut ApplicationWorld) {
    click_ray(world, [[-2.0, -1.25, 5.0], [-2.0, -1.25, -5.0]]);
}

/// Front/side planar face of `body-properties-start.opd` (x = 0).
pub(super) fn pick_side_face(world: &mut ApplicationWorld) {
    click_ray(world, [[5.0, -1.25, 1.0], [-5.0, -1.25, 1.0]]);
}

/// Bottom planar face of `body-properties-start.opd` (z = 0).
pub(super) fn pick_bottom_face(world: &mut ApplicationWorld) {
    click_ray(world, [[-2.0, -1.25, -5.0], [-2.0, -1.25, 5.0]]);
}

/// Straight edge of `body-properties-start.opd` along top-front edge (y = 0, z = 2.0).
pub(super) fn pick_straight_edge(world: &mut ApplicationWorld) {
    click_ray(world, [[-2.0, 0.0, 5.0], [-2.0, 0.0, -5.0]]);
}

/// Cylindrical inner wall of `nine-mm-internal-wall.opd` (r = 0.45 cm, z in [0.0, 0.2]).
pub(super) fn pick_cylindrical_hole_face(world: &mut ApplicationWorld) {
    click_ray(world, [[0.0, 0.0, 0.1], [2.0, 0.0, 0.1]]);
}

pub(super) fn accept_fixed_on_top(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "Fixed", "Constraints", FIXED_WIN);
    pick_top_face(world);
    click_win(world, FIXED_WIN, "OK");
}

pub(super) fn accept_force_on_top(world: &mut ApplicationWorld, value: &str) {
    click_ribbon_or_open(world, "Force", "Loads", FORCE_WIN);
    pick_top_face(world);
    replace_input_in_window(world, FORCE_WIN, "Magnitude (N)", value);
    click_win(world, FORCE_WIN, "OK");
}

pub(super) fn accept_force_on_bottom(world: &mut ApplicationWorld, value: &str) {
    click_ribbon_or_open(world, "Force", "Loads", FORCE_WIN);
    pick_bottom_face(world);
    replace_input_in_window(world, FORCE_WIN, "Magnitude (N)", value);
    click_win(world, FORCE_WIN, "OK");
}

pub(super) fn run_generate_and_close(world: &mut ApplicationWorld) {
    click_ribbon_or_open(world, "GenerateShape", "Generate", GENERATE_WIN);
    click_win(world, GENERATE_WIN, "Run");
    click_win(world, GENERATE_WIN, "Close");
}

pub(super) fn clean_output_dir(world: &mut ApplicationWorld) -> PathBuf {
    let dir = world.scratch_folder().join("sg-output");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub(super) fn sg_state(world: &mut ApplicationWorld) -> oblikovati_gui::GuiShapeGeneratorState {
    world
        .state()
        .shape_generator
        .expect("expected shape_generator state")
}

pub(super) fn _keep_shell_action_import(_: GuiShellAction) {}
