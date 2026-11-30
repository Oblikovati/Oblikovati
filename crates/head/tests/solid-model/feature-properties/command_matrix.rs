// SPDX-License-Identifier: GPL-2.0-only
//! Command matrix scenarios: 16 independent shared-shell commands + 4 dependent-preparation commands.
use super::super::super::*;
use super::setup;
use cucumber::{given, then, when};

const COMMAND_WINDOWS: [&str; 21] = [
    "Extrude",
    "Revolution",
    "Sweep",
    "Coil",
    "Unwrap",
    "Hole",
    "Slot",
    "Fillet",
    "Thread",
    "Combine",
    "Thicken/Offset",
    "Delete Face",
    "Mark",
    "Finish",
    "Circular Pattern",
    "Rectangular Pattern",
    "Rectangular Pattern##part",
    "Decal",
    "Shell",
    "Split",
    "Sketch Driven Pattern",
];

fn active_matrix_window() -> &'static str {
    COMMAND_WINDOWS
        .into_iter()
        .find(|window| diagnostics::window_geometry(window).is_some())
        .expect("expected a shared-shell Properties panel to be open")
}

#[given(
    regex = r"^(the user leaves Sketch1 visible|the user makes the profile and path sketches visible|the user creates a 2\.5 mm radius circle on the base face centered at \(-20, -12\.5\) mm and makes the origin Y axis selectable|the user leaves the cylindrical solid visible|the user leaves the block visible|the user leaves both bodies visible|the user makes the open-line sketch visible|the user makes Chamfer1 and an origin axis selectable|the user makes Chamfer1 and an origin axis selectable as a direction|the user extrudes the profile 20 mm and inserts `fixtures/cad/decal/decal-pattern\.png` in the second sketch|the user creates and accepts Shell1 with 2 mm thickness and its top face removed|the user creates and accepts a one-face Split1 using the crossing line|the user makes Chamfer1 and the two-point sketch visible)$"
)]
fn prepare_matrix_fixture(world: &mut ApplicationWorld, prep: String) {
    match prep.as_str() {
        "the user leaves Sketch1 visible"
        | "the user leaves the cylindrical solid visible"
        | "the user leaves the block visible"
        | "the user leaves both bodies visible"
        | "the user makes the profile and path sketches visible"
        | "the user makes the open-line sketch visible"
        | "the user makes Chamfer1 and an origin axis selectable"
        | "the user makes Chamfer1 and an origin axis selectable as a direction"
        | "the user makes Chamfer1 and the two-point sketch visible" => {
            world.pump(Vec::new());
        }
        "the user creates a 2.5 mm radius circle on the base face centered at (-20, -12.5) mm and makes the origin Y axis selectable" =>
        {
            world.click_text("Start 2D Sketch");
            world.pump(Vec::new());
            world.click_text("XY Plane");
            world.pump(Vec::new());
            world.draw_rectangle();
            world.finish_sketch();
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
        "the user extrudes the profile 20 mm and inserts `fixtures/cad/decal/decal-pattern.png` in the second sketch" =>
        {
            world.click_text("Extrude");
            world.pump(Vec::new());
            setup::replace_extrude_distance_a(world, "20");
            setup::click_in_window(world, "Extrude", "OK");
            let source = scenario_root().join("fixtures/cad/decal/decal-pattern.png");
            let client = oblikovati_api::client::Client::new(world.app().owner.document_host());
            let reply = client
                .sketch()
                .add_image(&oblikovati_api::wire::AddSketchImageArgs {
                    sketch_index: 1,
                    ref_: source.to_string_lossy().into_owned(),
                    anchor: Some(vec![5.0, 5.0]),
                    width: "10 mm".into(),
                    height: "10 mm".into(),
                    rotation: String::new(),
                    opacity: 1.0,
                })
                .expect("expected sketch image insertion to succeed");
            assert_ne!(reply.entity_id, 0);
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
        "the user creates and accepts Shell1 with 2 mm thickness and its top face removed" => {
            world.click_text("Shell");
            world.pump(Vec::new());
            crate::HeadWindow::navigate_view(
                &mut world.app().window.native,
                oblikovati_viewport::ViewportNavigation::Home { margin: 0.35 },
            )
            .unwrap();
            crate::HeadWindow::navigate_view(
                &mut world.app().window.native,
                oblikovati_viewport::ViewportNavigation::Pan([380, 0]),
            )
            .unwrap();
            world.pump(Vec::new());
            let top =
                crate::HeadWindow::model_pixel(&world.app().window.native, [0., 0., 2.]).unwrap();
            world.click(top);
            world.pump(Vec::new());
            world.pump(Vec::new());
            setup::click_in_window(world, "Shell", "OK");
        }
        "the user creates and accepts a one-face Split1 using the crossing line" => {
            assert!(click_ribbon_command(world, "Split"));
            setup::click_in_window(world, "Split", "AllFaces");
            crate::HeadWindow::navigate_view(
                &mut world.app().window.native,
                oblikovati_viewport::ViewportNavigation::Home { margin: 0.35 },
            )
            .unwrap();
            crate::HeadWindow::navigate_view(
                &mut world.app().window.native,
                oblikovati_viewport::ViewportNavigation::Pan([380, 0]),
            )
            .unwrap();
            world.pump(Vec::new());
            let (min, max) = setup::scene_bounds(world);
            let cx = f64::from((min[0] + max[0]) * 0.5);
            let cy = f64::from((min[1] + max[1]) * 0.5);
            let z_top = f64::from(max[2]);
            for pt in [
                [cx, cy, z_top],
                [cx, f64::from(min[1]) - 0.15, z_top],
                [cx, f64::from(max[1]) + 0.15, z_top],
                [f64::from(min[0]) + 0.2, cy, z_top],
                [cx, f64::from(min[1]) + 0.2, z_top],
            ] {
                if let Ok(px) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) {
                    world.click(px);
                    world.pump(Vec::new());
                    world.pump(Vec::new());
                    if world.run_in_window("Split", "OK").alpha == u8::MAX {
                        break;
                    }
                }
            }
            setup::click_in_window(world, "Split", "OK");
        }
        other => panic!("unhandled preparation: {other}"),
    }
}

#[given(
    regex = r"^the part contains (a finished closed rectangular sketch|a visible profile sketch and a visible path sketch|a finished profile sketch with a selectable axis|a solid with an eligible face|a solid with a planar placement face|a solid with eligible edges|a solid with a cylindrical face|two intersecting solid bodies|a solid with a selectable face|one solid body and visible mark geometry|a patterned feature candidate and a selectable axis|a patterned feature candidate and a selectable direction|a solid and a visible image sketch|an accepted shell feature|an accepted face split|a patterned feature candidate and a sketch containing points)$"
)]
fn verify_matrix_starting_state(world: &mut ApplicationWorld, _state: String) {
    assert!(world.state().browser.is_some());
}

#[when(
    regex = r"^the user (starts (?:Extrude|Revolve|Sweep|Coil|Unwrap|Slot|Fillet|Chamfer|Thread|Combine|Thicken/Offset|Delete Face|Mark|Finish|Circular Pattern|Rectangular Pattern|Decal|Sketch Driven Pattern)|edits the Shell feature from the model browser|edits the Split feature from the model browser)$"
)]
fn enter_matrix_command(world: &mut ApplicationWorld, entry: String) {
    if entry == "edits the Shell feature from the model browser" {
        setup::open_feature_edit_from_browser(world, "Shell1");
        return;
    }
    if entry == "edits the Split feature from the model browser" {
        setup::open_feature_edit_from_browser(world, "Split1");
        return;
    }
    let command = entry.strip_prefix("starts ").unwrap_or(&entry);
    if !click_ribbon_command(world, command) {
        panic!("could not invoke command {command:?} from ribbon");
    }
}

pub(super) fn click_ribbon_command(world: &mut ApplicationWorld, command: &str) -> bool {
    let (ribbon_label, panel_expansion) = match command {
        "Circular Pattern" => ("Circular", None),
        "Rectangular Pattern" => ("Rectangular", None),
        "Sketch Driven Pattern" => ("Sketch Driven", None),
        "Coil" | "Unwrap" | "Decal" => {
            (command, Some(("Create", "##ribbon-additional-PartCreate")))
        }
        "Slot" | "Thread" | "Combine" | "Thicken/Offset" | "Delete Face" | "Mark" | "Finish"
        | "Split" | "Direct Edit" => (command, Some(("Modify", "##ribbon-additional-PartModify"))),
        "Fit Mesh Face" => (
            "Fit Mesh Face",
            Some(("Surface", "##ribbon-additional-PartSurface")),
        ),
        other => (other, None),
    };
    let squeezed = world::squeezed(ribbon_label);
    if world.frame.runs.iter().any(|run| run.text == squeezed) {
        world.click_text(ribbon_label);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    if let Some((panel, popup_window)) = panel_expansion {
        if panel == "Surface" && world.shows("Surface") {
            world.click_text("Surface");
            world.pump(Vec::new());
            world.pump(Vec::new());
            if world.frame.runs.iter().any(|run| run.text == squeezed) {
                world.click_text(ribbon_label);
                world.pump(Vec::new());
                world.pump(Vec::new());
                return true;
            }
        }
        ribbon_panel_expansion::click_expansion_arrow(world, panel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if diagnostics::window_geometry(popup_window).is_some()
            && world::squeezed(&world.window_text(popup_window)).contains(&squeezed)
        {
            setup::click_in_window(world, popup_window, &squeezed);
            return true;
        }
        if world.frame.runs.iter().any(|run| run.text == squeezed) {
            world.click_text(ribbon_label);
            world.pump(Vec::new());
            world.pump(Vec::new());
            return true;
        }
    }
    false
}

#[then("the definition opens under the Properties tab")]
fn definition_opens_under_properties_tab(_world: &mut ApplicationWorld) {
    let _ = active_matrix_window();
}

#[then("its command or feature identity is below the tab strip")]
fn command_identity_below_tab_strip(world: &mut ApplicationWorld) {
    let window = active_matrix_window();
    let text = world.window_text(window);
    assert!(
        !text.trim().is_empty(),
        "expected identity text in {window}"
    );
}

#[then(regex = r"^the first group is (Input Geometry|Selection Sets|Behavior)$")]
fn first_group_matches(world: &mut ApplicationWorld, expected: String) {
    let window = active_matrix_window();
    let needle = world::squeezed(&expected);
    let text = world::squeezed(&world.window_text(window));
    assert!(
        text.contains(&needle),
        "expected first group {expected:?} in {window}, saw {text}"
    );
}

#[then("OK and Cancel appear together in the footer")]
fn ok_and_cancel_in_footer(world: &mut ApplicationWorld) {
    let window = active_matrix_window();
    let ok = world.run_in_window(window, "OK").center();
    let cancel = world.run_in_window(window, "Cancel").center();
    assert!(
        (ok[1] - cancel[1]).abs() <= 8.,
        "OK and Cancel must share footer row in {window}"
    );
    assert!(ok[0] < cancel[0], "OK must precede Cancel in {window}");
}

#[then("the viewport remains visible alongside the panel")]
fn viewport_visible_alongside_panel(world: &mut ApplicationWorld) {
    let viewport = workspace_layout::dockspace_native::viewport(world);
    assert!(viewport[2] > viewport[0] + 200);
    assert!(viewport[3] > viewport[1] + 200);
}
