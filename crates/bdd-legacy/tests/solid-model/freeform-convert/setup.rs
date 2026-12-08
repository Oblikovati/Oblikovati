// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Freeform Convert scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::GuiFreeformConvertPreview;
use oblikovati_viewport::ViewportNavigation;

pub(super) const CONVERT_WINDOW: &str = "Convert to Freeform";

pub(super) fn open_body_properties_fixture(world: &mut ApplicationWorld) {
    let source =
        super::super::super::scenario_root().join("fixtures/cad/body-properties-start.opd");
    let copy = world
        .scratch_folder()
        .join(source.file_name().expect("fixture file name"));
    std::fs::copy(source, &copy).expect("copy body-properties-start.opd");
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .expect("open body-properties-start.opd");
    world.pump(Vec::new());
    world.activate_through_tab(document);
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
}

pub(super) fn open_convert_command(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "CreateFreeform") {
        let panel = world.run("CreateFreeform").center();
        world.click(super::super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        let convert = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|r| r.text == "Convert")
            .unwrap_or_else(|| {
                panic!(
                    "expected Convert in Create Freeform popup, saw {}",
                    world.text()
                )
            })
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(convert));
    } else if let Some(convert_run) = world
        .frame
        .runs
        .iter()
        .find(|r| r.text == "Convert")
        .cloned()
    {
        world.click(super::super::super::diagnostics::pointer_pixels(
            convert_run.center(),
        ));
    } else {
        panic!(
            "expected Convert or Create Freeform in ribbon, saw {}",
            world.text()
        );
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(CONVERT_WINDOW).is_some(),
        "expected Convert to Freeform dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn select_top_planar_face(world: &mut ApplicationWorld) {
    // Pan right slightly so the solid top face is clear of the left-docked dialog.
    let _ = crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([180, 0]),
    );
    world.pump(Vec::new());
    // In body-properties-start.opd, block spans [-4..0, -2.5..0, 0..2.0] cm.
    let candidates = [
        [-2.0, -1.25, 2.0],
        [-1.5, -1.25, 2.0],
        [-2.5, -1.25, 2.0],
        [-2.0, -0.75, 2.0],
    ];
    for point in candidates {
        if let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, point) {
            world.click(pixel);
            world.pump(Vec::new());
            world.pump(Vec::new());
            world.pump(Vec::new());
            if world.state().freeform_convert_preview.is_some() {
                return;
            }
        }
    }
    panic!(
        "expected click on top planar face to produce Convert preview, state={:?}",
        world.state().freeform_convert_preview
    );
}

pub(super) fn assert_convert_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_convert_preview
        .expect("expected Convert preview state");
    assert_eq!(
        preview.result,
        GuiFreeformConvertPreview::Ready,
        "expected Ready Convert preview, saw {:?}",
        preview.result
    );
}

pub(super) fn choose_direction_spacing(
    world: &mut ApplicationWorld,
    direction_label: &str,
    target_mode: &str,
) {
    let row = world.run_in_window(CONVERT_WINDOW, direction_label).clone();
    let (origin, size) =
        super::super::super::diagnostics::window_geometry(CONVERT_WINDOW).expect("convert window");
    let combo_click = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.65,
        row.center()[1],
    ]);
    world.click(combo_click);
    world.pump(Vec::new());
    world.pump(Vec::new());
    // Find the popup item matching target_mode (last occurrence is inside the combo popup).
    let item = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == target_mode)
        .unwrap_or_else(|| {
            panic!(
                "expected combo option {target_mode:?} for {direction_label}, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(item));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_length_increment_arrow(world: &mut ApplicationWorld) {
    let (origin, size) =
        super::super::super::diagnostics::window_geometry(CONVERT_WINDOW).expect("convert window");
    let plus = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let p = run.center();
            run.text == "+"
                && p[0] >= origin[0]
                && p[0] <= origin[0] + size[0]
                && p[1] >= origin[1]
                && p[1] <= origin[1] + size[1]
        })
        .unwrap_or_else(|| {
            panic!(
                "expected Length '+' increment button in Convert dialog, saw {}",
                world.window_text(CONVERT_WINDOW)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(plus));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn count_color_triangles(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - target[0]).abs() < 0.03
                && (tri.color[1] - target[1]).abs() < 0.03
                && (tri.color[2] - target[2]).abs() < 0.03
        })
        .count()
}
