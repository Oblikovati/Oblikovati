// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Author iMate scenarios (#3918).
use super::super::super::*;
use oblikovati_gui::{GuiIMateAssemblyType, GuiIMateCategory, GuiIMatePreview, GuiIMateSolution};
use oblikovati_viewport::ViewportNavigation;

pub(super) const IMATE_WINDOW: &str = "Create iMate";

pub(super) fn click_imate_ribbon(world: &mut ApplicationWorld) {
    world.click_text("Manage");
    world.pump(Vec::new());
    world.pump(Vec::new());
    if !world.frame.runs.iter().any(|run| run.text == "iMate")
        && let Some(author) = world.frame.runs.iter().find(|run| run.text == "Author")
    {
        let center = author.center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == "iMate")
        .unwrap_or_else(|| panic!("expected iMate ribbon button, saw {}", world.text()))
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(IMATE_WINDOW).is_some(),
        "expected Create iMate dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn click_panel_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(IMATE_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_panel_contains(world: &mut ApplicationWorld, needle: &str) {
    let squeezed = super::super::super::world::squeezed(needle);
    let (pos, size) = super::super::super::diagnostics::window_geometry(IMATE_WINDOW)
        .unwrap_or_else(|| panic!("expected {IMATE_WINDOW} window"));
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            x >= pos[0]
                && x <= pos[0] + size[0]
                && y >= pos[1]
                && y <= pos[1] + size[1]
                && run.text.contains(&squeezed)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected control containing {needle:?} in {IMATE_WINDOW}, saw {}",
                world.window_text(IMATE_WINDOW)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn frame_part_clear_of_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([360, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

fn scene_bounds(world: &mut ApplicationWorld) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for tri in &world.app().window.scene_triangles {
        for vertex in tri.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(vertex[axis]);
                max[axis] = max[axis].max(vertex[axis]);
            }
        }
    }
    (min, max)
}

pub(super) fn has_selected_entity(world: &mut ApplicationWorld) -> bool {
    world
        .state()
        .imate_preview
        .as_ref()
        .is_some_and(|preview| preview.request.entity.is_some())
}

pub(super) fn click_visible_side_face(world: &mut ApplicationWorld) {
    frame_part_clear_of_panel(world);
    let (min, max) = scene_bounds(world);
    let cx = f64::from((min[0] + max[0]) * 0.5);
    let cy = f64::from((min[1] + max[1]) * 0.5);
    let cz = f64::from((min[2] + max[2]) * 0.5);
    // Try visible side faces first (y = min_y, x = max_x, y = max_y, x = min_x).
    let candidates = [
        [cx, f64::from(min[1]), cz],
        [f64::from(max[0]), cy, cz],
        [cx, f64::from(max[1]), cz],
        [f64::from(min[0]), cy, cz],
    ];
    for base in candidates {
        for delta in [[0.0, 0.0, 0.0], [0.0, 0.0, 0.15], [0.0, 0.0, -0.15]] {
            let pt = [base[0] + delta[0], base[1] + delta[1], base[2] + delta[2]];
            let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) else {
                continue;
            };
            world.click(pixel);
            world.pump(Vec::new());
            world.pump(Vec::new());
            if has_selected_entity(world) {
                return;
            }
        }
    }
    panic!(
        "expected visible planar side face click to select iMate entity; preview={:?}",
        world.state().imate_preview
    );
}

pub(in super::super::super) fn create_imate_on_side_face(world: &mut ApplicationWorld) {
    click_imate_ribbon(world);
    click_visible_side_face(world);
    assert!(
        matches!(
            world.state().imate_preview.as_ref().map(|p| &p.result),
            Some(GuiIMatePreview::Ready)
        ),
        "expected Ready iMate preview after picking side face"
    );
    click_panel_control(world, "OK");
    assert!(
        super::super::super::diagnostics::window_geometry(IMATE_WINDOW).is_none(),
        "expected Create iMate to close after OK"
    );
}

pub(super) fn open_edit_imate1(world: &mut ApplicationWorld) {
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    if !model.contains("iMate:1") {
        let folder = world.run_in_window("Model", "iMates").center();
        world.click(super::super::super::diagnostics::pointer_pixels(folder));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let model = super::super::super::world::squeezed(&world.window_text("Model"));
    let label = if model.contains("iMate:1(suppressed)") {
        "iMate:1(suppressed)"
    } else {
        "iMate:1"
    };
    let row = world.run_in_window("Model", label).center();
    world.right_click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let edit = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| world.frame.is_popup_row(run) && run.text == "EditiMate")
        .unwrap_or_else(|| panic!("expected Edit iMate popup item, saw {}", world.text()))
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(edit));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(IMATE_WINDOW).is_some(),
        "expected Edit iMate dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn replace_input_below_label(world: &mut ApplicationWorld, label: &str, text: &str) {
    let target = if label == "Offset"
        && super::super::super::world::squeezed(&world.window_text(IMATE_WINDOW))
            .contains("0.000mm")
    {
        world.run_in_window(IMATE_WINDOW, "0.000mm").center()
    } else {
        let squeezed = super::super::super::world::squeezed(label);
        let label_run = world.run_in_window(IMATE_WINDOW, &squeezed);
        [label_run.minimum[0] + 40.0, label_run.maximum[1] + 10.0]
    };
    world.click(super::super::super::diagnostics::pointer_pixels(target));
    world.pump(Vec::new());
    world.key(oblikovati_viewport::ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text(text);
    world.key(oblikovati_viewport::ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expand_dialog(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    if text.contains(">>More") {
        click_panel_contains(world, "More");
    }
}

pub(super) fn open_matching_list(world: &mut ApplicationWorld) {
    expand_dialog(world);
    let text = super::super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    if text.contains(">MatchingList") {
        click_panel_contains(world, "Matching List");
    }
}

pub(super) fn add_matching_name(world: &mut ApplicationWorld, name: &str) {
    open_matching_list(world);
    click_panel_control(world, "Add");
    let add_run = world.run_in_window(IMATE_WINDOW, "Add");
    let input_pos = [add_run.minimum[0] + 40.0, add_run.maximum[1] + 12.0];
    world.click(super::super::super::diagnostics::pointer_pixels(input_pos));
    world.pump(Vec::new());
    world.type_text(name);
    world.key(oblikovati_viewport::ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_assembly_state(
    world: &mut ApplicationWorld,
    expected_cat: GuiIMateCategory,
    expected_type: GuiIMateAssemblyType,
    expected_sol: GuiIMateSolution,
) {
    let preview = world
        .state()
        .imate_preview
        .expect("expected active iMate preview");
    assert_eq!(preview.request.category, expected_cat);
    assert_eq!(preview.request.assembly_type, expected_type);
    assert_eq!(preview.request.solution, expected_sol);
}
