// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Surface Repair Bodies scenarios (repair-bodies-01..13, #3918).
use super::super::super::*;
use oblikovati_viewport::ViewportPhysicalKey;
use std::path::PathBuf;
use std::sync::Mutex;

pub(super) const REPAIR_BODIES_WINDOW: &str = "Repair Bodies";

static STAGED_PART: Mutex<Option<PathBuf>> = Mutex::new(None);
static SAVED_NORMAL: Mutex<Option<[f64; 3]>> = Mutex::new(None);

pub(super) fn set_staged_part(path: PathBuf) {
    *STAGED_PART.lock().unwrap() = Some(path);
}

pub(super) fn staged_part() -> PathBuf {
    STAGED_PART
        .lock()
        .unwrap()
        .clone()
        .expect("expected staged part path from stage-two-bodies-plus-import.py")
}

pub(super) fn set_saved_normal(normal: [f64; 3]) {
    *SAVED_NORMAL.lock().unwrap() = Some(normal);
}

pub(super) fn saved_normal() -> [f64; 3] {
    SAVED_NORMAL
        .lock()
        .unwrap()
        .expect("expected saved normal direction before Reverse Normal Apply")
}

pub(super) fn open_disposable_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world.scratch_folder().join(source.file_name().unwrap());
    std::fs::copy(&source, &copy).unwrap();
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn stage_two_bodies_plus_import(world: &mut ApplicationWorld) {
    let import_dir = super::super::super::scenario_root().join("fixtures/cad/import");
    let target = world.scratch_folder().join("staged-repair-bodies");
    if target.exists() {
        let _ = std::fs::remove_dir_all(&target);
    }
    std::fs::create_dir_all(&target).unwrap();
    let mesh = target.join("single-solid.stp");
    let part = target.join("two-bodies-plus-import-candidate.opd");
    std::fs::copy(import_dir.join("single-solid.stp"), &mesh).unwrap();
    let raw =
        std::fs::read_to_string(import_dir.join("two-bodies-plus-import-candidate.opd")).unwrap();
    let old = "P:/MCAD-Scenarios/fixtures/cad/import/single-solid.stp";
    assert_eq!(
        raw.matches(old).count(),
        1,
        "expected 1 STEP path in fixture"
    );
    let rewritten = raw.replace(old, &mesh.to_string_lossy().replace('\\', "/"));
    let package =
        oblikovati_persistence::package::DocumentPackage::decode(rewritten.as_bytes()).unwrap();
    let digest = package
        .recipe_digest()
        .unwrap()
        .expect("expected recipe digest")
        .to_string();
    let updated: String = rewritten
        .lines()
        .map(|line| {
            if line.starts_with("  modelDigest: ") {
                format!("  modelDigest: {digest}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&part, updated).unwrap();
    assert!(part.exists(), "expected staged part at {}", part.display());
    set_staged_part(part);
}

pub(super) fn open_staged_two_bodies_part(world: &mut ApplicationWorld) {
    let path = staged_part();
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

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
    // Tilt from (-X, -Y, +Z) octant so (-1,-1,0), (0,-2,0), (2,-1,0) are completely unobstructed
    // by Extrude1 (x>=0, y>=0) and the +Z/-Z face normal projects clearly in screen space.
    aim_camera_at(
        world,
        [-2.0, -0.5, 0.0],
        [-6.0, -7.0, 14.0],
        [0.0, 0.0, 1.0],
        13.0,
    );
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) -> bool {
    let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point) else {
        return false;
    };
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    true
}

pub(super) fn open_repair_bodies_from_surface_panel(world: &mut ApplicationWorld) {
    let direct = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "RepairBodies")
        .map(|run| run.center());
    if let Some(center) = direct {
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
    } else {
        let surface = world.run("Surface").center();
        world.click(super::super::super::diagnostics::pointer_pixels(surface));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let btn = world.run("RepairBodies").center();
        world.click(super::super::super::diagnostics::pointer_pixels(btn));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        super::super::super::diagnostics::window_geometry(REPAIR_BODIES_WINDOW).is_some(),
        "expected Repair Bodies dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn click_window_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let needle = super::super::super::world::squeezed(label);
    let (origin, size) = super::super::super::diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected window {window:?} open, saw {}", world.text()));
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| {
            run.text == needle
                && run.center()[0] >= origin[0]
                && run.center()[0] <= origin[0] + size[0]
                && run.center()[1] >= origin[1]
                && run.center()[1] <= origin[1] + size[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "expected control {label:?} in {window:?}, saw {}",
                world.window_text(window)
            )
        });
    world.click(super::super::super::diagnostics::pointer_pixels(
        run.center(),
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn window_button_enabled(world: &ApplicationWorld, window: &str, label: &str) -> bool {
    let needle = super::super::super::world::squeezed(label);
    let (origin, size) = super::super::super::diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected window {window:?} open"));
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| {
            run.text == needle
                && run.center()[0] >= origin[0]
                && run.center()[0] <= origin[0] + size[0]
                && run.center()[1] >= origin[1]
                && run.center()[1] <= origin[1] + size[1]
        })
        .unwrap_or_else(|| panic!("expected control {label:?} in {window:?}"));
    run.alpha == u8::MAX
}

pub(super) fn click_repair_ribbon_button(world: &mut ApplicationWorld, label: &str) {
    let needle = super::super::super::world::squeezed(label);
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == needle)
        .unwrap_or_else(|| {
            panic!(
                "expected Repair ribbon command {label:?}, saw {}",
                world.text()
            )
        });
    world.click(super::super::super::diagnostics::pointer_pixels(
        run.center(),
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_converted_step_and_accept_repair(world: &mut ApplicationWorld) {
    if super::super::super::diagnostics::window_geometry(REPAIR_BODIES_WINDOW).is_none() {
        open_repair_bodies_from_surface_panel(world);
    }
    pan_clear_of_panel(world);
    // Converted single-solid.stp top planar face lies at z = 0 cm, x in [-2, 2], y in [-2, 2].
    // (-1.0, -1.0, 0.0) is completely clear of Extrude1 (x in [0,4], y in [0,3]).
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
    if !window_button_enabled(world, REPAIR_BODIES_WINDOW, "OK") {
        // Fallback: click Solid1:1 in browser if view angle occluded (-1,-1,0).
        let row = world.run_in_window("Model", "Solid1:1").center();
        world.click(super::super::super::diagnostics::pointer_pixels(row));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        window_button_enabled(world, REPAIR_BODIES_WINDOW, "OK"),
        "expected OK enabled after selecting converted STEP solid"
    );
    click_window_button(world, REPAIR_BODIES_WINDOW, "OK");
    world.pump(Vec::new());
    assert!(
        world.state().repair_environment.is_some(),
        "expected Repair environment active after accepting Repair Bodies"
    );
}

pub(super) fn unstitch_top_face_and_stitch_base3(world: &mut ApplicationWorld) {
    click_repair_ribbon_button(world, "Unstitch");
    pan_clear_of_panel(world);
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
    click_window_button(world, "Unstitch", "Apply");
    click_window_button(world, "Unstitch", "Cancel");
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 2);
    assert_eq!(browser.surface_bodies.len(), 1);
    click_repair_ribbon_button(world, "Stitch");
    click_window_button(world, "Stitch", "Body");
    pan_clear_of_panel(world);
    assert!(click_model_point(world, [-1.0, -1.0, 0.0]));
    click_window_button(world, "Stitch", "OK");
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 3);
    assert!(
        browser.bodies.iter().any(|b| b.name == "Base3"),
        "expected stitched solid named Base3, saw {:?}",
        browser.bodies
    );
}

pub(super) fn aim_camera_at(
    world: &mut ApplicationWorld,
    target: [f64; 3],
    eye: [f64; 3],
    up: [f64; 3],
    scale: f64,
) {
    let dir = [eye[0] - target[0], eye[1] - target[1], eye[2] - target[2]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
        .sqrt()
        .max(1.0);
    let far_eye = [
        target[0] + dir[0] / len * 360.0,
        target[1] + dir[1] / len * 360.0,
        target[2] + dir[2] / len * 360.0,
    ];
    let camera = oblikovati_viewport::ViewportCamera {
        eye: far_eye,
        target,
        up,
        scale,
        near: 1.0,
        far: 900.0,
        perspective: false,
    };
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, camera).unwrap();
    world.pump(Vec::new());
}

pub(super) fn create_torus_and_seven_surfaces(world: &mut ApplicationWorld) {
    // 1. Revolve Sketch9 360 degrees about its centerline first (Sketch9 is the unconsumed sketch).
    aim_camera_at(
        world,
        [86.0, 2.0, 0.0],
        [86.0, 2.0, 20.0],
        [0.0, 1.0, 0.0],
        18.0,
    );
    world.click_text("Revolve");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry("Revolution").is_some(),
        "expected Revolution panel to open, saw {}",
        world.text()
    );
    if !world.window_text("Revolution").contains("1 Axis")
        && !super::super::super::world::squeezed(&world.window_text("Revolution")).contains("1Axis")
    {
        assert!(click_model_point(world, [90.0, 0.0, 0.0]));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    if world.frame.runs.iter().any(|run| run.text == "NewSolid") {
        click_window_button(world, "Revolution", "New Solid");
    }
    assert!(
        window_button_enabled(world, "Revolution", "OK"),
        "expected OK enabled in Revolution, preview={:?}, panel={}",
        world.state().revolve_preview,
        world.window_text("Revolution")
    );
    click_window_button(world, "Revolution", "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());

    // 2. Create 6 zero-offset surfaces from the 6 planar block faces + 7th 1 mm top offset surface.
    let face_shots = [
        (
            [-2.0, -1.25, 2.0],
            [-4.5, -1.25, 1.0],
            [-4.5, -1.25, 20.0],
            [0.0, 1.0, 0.0],
            "0 mm",
        ),
        (
            [-2.0, -2.5, 1.0],
            [-4.5, -1.25, 1.0],
            [-4.5, -20.0, 1.0],
            [0.0, 0.0, 1.0],
            "0 mm",
        ),
        (
            [0.0, -1.25, 1.0],
            [0.0, -3.5, 1.0],
            [20.0, -3.5, 1.0],
            [0.0, 0.0, 1.0],
            "0 mm",
        ),
        (
            [-2.0, -1.25, 0.0],
            [0.5, -1.25, 1.0],
            [0.5, -1.25, -20.0],
            [0.0, 1.0, 0.0],
            "0 mm",
        ),
        (
            [-2.0, 0.0, 1.0],
            [0.5, 0.0, 1.0],
            [0.5, 20.0, 1.0],
            [0.0, 0.0, 1.0],
            "0 mm",
        ),
        (
            [-4.0, -1.25, 1.0],
            [-4.0, 1.0, 1.0],
            [-24.0, 1.0, 1.0],
            [0.0, 0.0, 1.0],
            "0 mm",
        ),
    ];
    for (pt, target, eye, up, distance) in face_shots {
        create_offset_surface_on_face(world, pt, target, eye, up, distance);
    }
    // Temporarily hide coplanar Srf1 (0 mm top offset) so picking the block top face at z=2.0
    // is unambiguous, create Srf7 at 1 mm outward, then restore Srf1 visibility.
    let document = world.state().document.expect("expected active part");
    let srf1_key = world
        .state()
        .browser
        .expect("expected browser")
        .surface_bodies
        .first()
        .expect("expected Srf1")
        .key
        .clone();
    crate::HeadWork::browser_choice_from_gui(
        &mut world.app().owner,
        document,
        &oblikovati_gui::GuiBrowserChoice::BodyVisible {
            key: srf1_key.clone(),
            visible: false,
        },
    )
    .unwrap();
    world.pump(Vec::new());
    create_offset_surface_on_face(
        world,
        [-2.0, -1.25, 2.0],
        [-4.5, -1.25, 1.0],
        [-4.5, -1.25, 20.0],
        [0.0, 1.0, 0.0],
        "1 mm",
    );
    crate::HeadWork::browser_choice_from_gui(
        &mut world.app().owner,
        document,
        &oblikovati_gui::GuiBrowserChoice::BodyVisible {
            key: srf1_key,
            visible: true,
        },
    )
    .unwrap();
    world.pump(Vec::new());
}

fn create_offset_surface_on_face(
    world: &mut ApplicationWorld,
    point: [f64; 3],
    target: [f64; 3],
    eye: [f64; 3],
    up: [f64; 3],
    distance: &str,
) {
    aim_camera_at(world, target, eye, up, 12.0);
    for _ in 0..3 {
        if super::super::super::diagnostics::window_geometry("##ribbon-additional-PartModify")
            .is_some()
        {
            break;
        }
        super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Modify");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let run = world
        .run_in_window("##ribbon-additional-PartModify", "Thicken/Offset")
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry("Thicken/Offset").is_some(),
        "expected Thicken/Offset panel open for {distance} at {point:?}"
    );
    click_window_button(world, "Thicken/Offset", "Surface");
    assert!(click_model_point(world, point));
    let row = world.run_in_window("Thicken/Offset", "Distance").clone();
    let (origin, size) =
        super::super::super::diagnostics::window_geometry("Thicken/Offset").unwrap();
    let field = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.68,
        row.center()[1],
    ]);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(distance);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_window_button(world, "Thicken/Offset", "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry("Thicken/Offset").is_none(),
        "expected Thicken/Offset to close after OK for {distance} at {point:?}"
    );
}
