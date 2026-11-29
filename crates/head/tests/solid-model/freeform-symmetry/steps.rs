// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Symmetry scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformBoxSide};

const BOX_WINDOW: &str = "Box";
const SYMMETRY_WINDOW: &str = "Symmetry";
const WARNING_WINDOW: &str = "Symmetry Warning";

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn given_creates_default_box_and_enters_freeform(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Box") {
        let center = world.run("Box").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    } else {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let center = world.run("Box").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(BOX_WINDOW).is_some(),
        "expected Box dialog to open"
    );
    let text = super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains("XYPlane") {
        let origin = world.run_in_window("Model", "Origin").center();
        world.click(super::super::diagnostics::pointer_pixels(origin));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains("XYPlane") {
            let origin = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::diagnostics::pointer_pixels(origin));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let xy = world.run_in_window("Model", "XYPlane").center();
    world.click(super::super::diagnostics::pointer_pixels(xy));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let origin_px = crate::HeadWindow::model_pixel(&world.app().window.native, [0.0, 0.0, 0.0])
        .unwrap_or_else(|e| panic!("model_pixel(origin): {e}"));
    world.click(origin_px);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    let ok = world.run_in_window(BOX_WINDOW, "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context after accepting Box"
    );
    world.expect_text("FinishFreeform");
    orient_isometric_for_picking(world);
}

#[when("Symmetry is chosen from the Symmetry menu")]
fn when_symmetry_chosen_from_menu(world: &mut ApplicationWorld) {
    let ribbon_btn = world.run("Symmetry").center();
    world.click(super::super::diagnostics::pointer_pixels(ribbon_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());
    // Verify the Symmetry popup menu contains Symmetry, Mirror, and disabled Clear Symmetry.
    let frame_text = super::super::world::squeezed(&world.text());
    assert!(
        frame_text.contains("Mirror") && frame_text.contains("ClearSymmetry"),
        "expected Symmetry menu to list Symmetry, Mirror, and Clear Symmetry; saw {frame_text}"
    );
    assert!(
        !world.run_is_enabled("ClearSymmetry"),
        "expected Clear Symmetry to be disabled in Symmetry menu"
    );
    let menu_item = world
        .frame
        .runs
        .iter()
        .filter(|r| super::super::world::squeezed(&r.text) == "Symmetry")
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .expect("expected Symmetry menu item in popup")
        .center();
    world.click(super::super::diagnostics::pointer_pixels(menu_item));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the dialog displays Face1 and Face2 selectors")]
fn then_dialog_displays_face1_and_face2(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(SYMMETRY_WINDOW).is_some(),
        "expected Symmetry dialog to open, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(SYMMETRY_WINDOW));
    assert!(
        text.contains("Face1") && text.contains("Face2"),
        "expected Face1 and Face2 selectors in Symmetry dialog, saw {text}"
    );
}

#[given("the Symmetry dialog is awaiting Face1")]
fn given_symmetry_dialog_awaiting_face1(world: &mut ApplicationWorld) {
    when_symmetry_chosen_from_menu(world);
    then_dialog_displays_face1_and_face2(world);
    let text = super::super::world::squeezed(&world.window_text(SYMMETRY_WINDOW));
    assert!(
        text.contains("Face1:SelectFace1(Active)"),
        "expected Face1 selector active initially, saw {text}"
    );
}

#[when("a freeform face is selected")]
fn when_freeform_face_selected(world: &mut ApplicationWorld) {
    click_model_point(world, [0.0, 0.0, 2.5]);
}

#[then("the dialog activates Face2")]
fn then_dialog_activates_face2(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SYMMETRY_WINDOW));
    assert!(
        text.contains("Face1:TopFace") && text.contains("Face2:SelectFace2(Active)"),
        "expected Face1 populated and Face2 active, saw {text}"
    );
}

#[then("the MCAD Software prompts for a face on the opposite side")]
fn then_prompts_for_opposite_face(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    assert!(
        text.contains("Selectafaceontheoppositeside"),
        "expected status prompt for opposite-side face, saw {text}"
    );
}

#[given("the first face selected for Face1 is the top face of the Box")]
fn given_first_face_is_top_face(world: &mut ApplicationWorld) {
    given_symmetry_dialog_awaiting_face1(world);
    when_freeform_face_selected(world);
    then_dialog_activates_face2(world);
}

#[when("an adjacent front face is selected for Face2")]
fn when_adjacent_front_face_selected(world: &mut ApplicationWorld) {
    click_model_point(world, [0.0, -2.5, 1.25]);
    let pick = world
        .state()
        .freeform_symmetry_pick
        .expect("expected front face pick for Face2");
    assert_eq!(
        pick.face.side,
        GuiFreeformBoxSide::Front,
        "expected Front face picked for Face2"
    );
}

#[then(
    "the MCAD Software reports that it could not determine symmetry and asks for different faces"
)]
fn then_reports_cannot_determine_symmetry(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(WARNING_WINDOW).is_some(),
        "expected Symmetry Warning modal to appear, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(WARNING_WINDOW));
    assert!(
        text.contains("Couldnotdeterminesymmetry") && text.contains("differentfaces"),
        "expected symmetry warning text, saw {text}"
    );
}

#[when("the warning is dismissed")]
fn when_warning_dismissed(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: [4, 4],
            modifiers: Default::default(),
        },
    )]);
    world.pump(Vec::new());
    let ok = world.run_in_window(WARNING_WINDOW, "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(WARNING_WINDOW).is_none(),
        "expected Symmetry Warning modal to close after OK"
    );
}

#[then("the Symmetry dialog remains open")]
fn then_symmetry_dialog_remains_open(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(SYMMETRY_WINDOW).is_some(),
        "expected Symmetry dialog to remain open"
    );
}

#[given("the warning for the adjacent face pair has been dismissed")]
fn given_warning_dismissed(world: &mut ApplicationWorld) {
    given_first_face_is_top_face(world);
    when_adjacent_front_face_selected(world);
    then_reports_cannot_determine_symmetry(world);
    when_warning_dismissed(world);
    then_symmetry_dialog_remains_open(world);
}

#[when("Face2 is activated")]
fn when_face2_activated(world: &mut ApplicationWorld) {
    let face2_btn = world
        .frame
        .runs
        .iter()
        .find(|r| {
            let s = super::super::world::squeezed(&r.text);
            s.starts_with("Face2:") && point_in_window(r.center(), SYMMETRY_WINDOW)
        })
        .expect("expected Face2 selector button in Symmetry dialog")
        .center();
    world.click(super::super::diagnostics::pointer_pixels(face2_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a different second face can be selected")]
fn then_different_second_face_can_be_selected(world: &mut ApplicationWorld) {
    let before = world
        .state()
        .freeform_symmetry_pick
        .expect("expected prior freeform_symmetry_pick");
    // Select the right side face (+X = 3.75 cm) as a distinct second face from Front (-Y).
    click_model_point(world, [3.75, 0.0, 1.25]);
    let pick = world
        .state()
        .freeform_symmetry_pick
        .expect("expected freeform_symmetry_pick after selecting a second face");
    assert!(
        pick.sequence > before.sequence,
        "expected new pick sequence > {}, got {}",
        before.sequence,
        pick.sequence
    );
    assert_ne!(
        pick.face, before.face,
        "expected a different second face from {:?}",
        before.face
    );
    assert_eq!(pick.face.side, GuiFreeformBoxSide::Right);
    if super::super::diagnostics::window_geometry(WARNING_WINDOW).is_some() {
        when_warning_dismissed(world);
    }
    then_symmetry_dialog_remains_open(world);
}

#[then("the Freeform workspace remains active")]
fn then_freeform_workspace_remains_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform workspace to remain active"
    );
    world.expect_text("FinishFreeform");
}

fn orient_isometric_for_picking(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(oblikovati_viewport::ViewportCamera {
            eye: [16.0, -18.0, 14.0],
            target: [0.0, 0.0, 1.25],
            up: [0.0, 0.0, 1.0],
            ..Default::default()
        })
        .expect("expected valid isometric camera");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_model_point(world: &mut ApplicationWorld, point_cm: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point_cm)
        .unwrap_or_else(|e| panic!("model_pixel({point_cm:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn point_in_window(point: [f32; 2], title: &str) -> bool {
    super::super::diagnostics::window_geometry(title).is_some_and(|(pos, size)| {
        (0..2).all(|axis| point[axis] >= pos[axis] && point[axis] <= pos[axis] + size[axis])
    })
}
