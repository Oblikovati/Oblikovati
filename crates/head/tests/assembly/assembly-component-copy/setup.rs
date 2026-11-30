// SPDX-License-Identifier: GPL-2.0-only
//! Shared live Wayland BDD helpers for Assembly Copy Components scenarios.
use super::super::*;
use oblikovati_gui::{GuiCopyComponentsAction, GuiCopyComponentsStage};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportNavigation};
use std::path::{Path, PathBuf};

pub(super) const COPY_WINDOW: &str = "Copy Components";
pub(super) const MODEL_WINDOW: &str = "Model";

pub(super) fn click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_window_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = world.run_in_window(window, label).center();
    click_at(world, diagnostics::pointer_pixels(center));
}

pub(in super::super) fn click_copy_control(world: &mut ApplicationWorld, label: &str) {
    click_window_control(world, COPY_WINDOW, label);
}

pub(super) fn stage_assembly_fixture(world: &mut ApplicationWorld) -> PathBuf {
    let source = scenario_root().join("fixtures/cad/assembly-constraint-curved-unique-candidate");
    let dest = world.scratch_folder().join("staged-assembly");
    copy_dir_recursive(&source, &dest);
    world.saved_path = Some(dest.clone());
    dest
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap_or_else(|e| panic!("mkdir {dst:?}: {e}"));
    for entry in std::fs::read_dir(src).unwrap_or_else(|e| panic!("readdir {src:?}: {e}")) {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target);
        } else {
            std::fs::copy(&path, &target)
                .unwrap_or_else(|e| panic!("copy {path:?} -> {target:?}: {e}"));
        }
    }
}

pub(super) fn open_staged_assembly(world: &mut ApplicationWorld) {
    let staged = world
        .saved_path
        .clone()
        .expect("expected staged assembly directory");
    let assembly_path = staged.join("assembly.oad");
    world
        .app()
        .owner
        .open_document_from_gui(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: assembly_path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("open staged assembly {assembly_path:?}: {e}"));
    for _ in 0..6 {
        world.pump(Vec::new());
    }
}

pub(super) fn open_copy_components(world: &mut ApplicationWorld) {
    click_window_control(world, "##application-ribbon", "Copy");
    assert!(
        diagnostics::window_geometry(COPY_WINDOW).is_some(),
        "expected Copy Components dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn select_browser_occurrence(world: &mut ApplicationWorld, name: &str) {
    click_window_control(world, MODEL_WINDOW, name);
}

pub(super) const INITIAL_OCCURRENCES: usize = 3;

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
    let _ = crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Fit { margin: 0.35 },
    );
    let _ = crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([220, 120]),
    );
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn point_blocked_by_window(pixel: [i32; 2], title: &str) -> bool {
    let Some(([x, y], [w, h])) = diagnostics::window_geometry(title) else {
        return false;
    };
    let min = diagnostics::pointer_pixels([x, y]);
    let max = diagnostics::pointer_pixels([x + w, y + h]);
    pixel[0] >= min[0] && pixel[0] <= max[0] && pixel[1] >= min[1] && pixel[1] <= max[1]
}

pub(super) fn click_occurrence_face_in_viewport(world: &mut ApplicationWorld, ordinal: usize) {
    let before = world
        .state()
        .copy_components
        .as_ref()
        .map_or(0, |copy| copy.rows.len());
    let try_pick = |world: &mut ApplicationWorld| -> bool {
        let triangles = world.app().window.scene_triangles.clone();
        let mut candidates: Vec<[i32; 2]> = Vec::new();
        for tri in &triangles {
            let cx = (tri.positions[0][0] + tri.positions[1][0] + tri.positions[2][0]) as f64 / 3.0;
            let cy = (tri.positions[0][1] + tri.positions[1][1] + tri.positions[2][1]) as f64 / 3.0;
            let cz = (tri.positions[0][2] + tri.positions[1][2] + tri.positions[2][2]) as f64 / 3.0;
            let matches_occ = if ordinal == 0 {
                cx < 18.0
            } else {
                (20.0..45.0).contains(&cx)
            };
            if !matches_occ {
                continue;
            }
            let Ok(pixel) =
                crate::HeadWindow::model_pixel(&world.app().window.native, [cx, cy, cz])
            else {
                continue;
            };
            if pixel[0] > 260
                && pixel[1] > 160
                && !point_blocked_by_window(pixel, COPY_WINDOW)
                && !point_blocked_by_window(pixel, MODEL_WINDOW)
                && !candidates.contains(&pixel)
            {
                candidates.push(pixel);
            }
        }
        for pixel in candidates.into_iter().step_by(3).take(12) {
            click_at(world, pixel);
            world.pump(Vec::new());
            let after = world
                .state()
                .copy_components
                .as_ref()
                .map_or(0, |copy| copy.rows.len());
            if after > before {
                return true;
            }
        }
        false
    };
    if !try_pick(world) {
        pan_clear_of_panel(world);
        assert!(
            try_pick(world),
            "expected unobstructed face hit for occurrence {ordinal}"
        );
    }
}

pub(super) fn move_and_click_viewport_placement(world: &mut ApplicationWorld, _target: [f64; 3]) {
    let pixel = [920, 420];
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers: Default::default(),
    })]);
    world.pump(Vec::new());
    click_at(world, pixel);
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }),
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: false,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn set_copy_relationships(world: &mut ApplicationWorld, desired: bool) {
    let current = world
        .state()
        .copy_components
        .as_ref()
        .expect("expected Copy Components open")
        .copy_relationships;
    if current != desired {
        click_copy_control(world, "CopyRelationships");
    }
    assert_eq!(
        world.state().copy_components.unwrap().copy_relationships,
        desired
    );
}

pub(super) fn set_ground_new_components(world: &mut ApplicationWorld, desired: bool) {
    let current = world
        .state()
        .copy_components
        .as_ref()
        .expect("expected Copy Components open")
        .ground_new_components;
    if current != desired {
        click_copy_control(world, "GroundNewComponents");
    }
    assert_eq!(
        world.state().copy_components.unwrap().ground_new_components,
        desired
    );
}

pub(super) fn set_file_name_rule(world: &mut ApplicationWorld, value: &str) {
    world
        .app()
        .owner
        .copy_components_from_gui(GuiCopyComponentsAction::SetFileNameRule(value.into()))
        .expect("expected SetFileNameRule to succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn set_display_name_rule(world: &mut ApplicationWorld, value: &str) {
    world
        .app()
        .owner
        .copy_components_from_gui(GuiCopyComponentsAction::SetDisplayNameRule(value.into()))
        .expect("expected SetDisplayNameRule to succeed");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn has_triangle_color(
    world: &mut ApplicationWorld,
    predicate: impl Fn([f32; 4]) -> bool,
) -> bool {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .any(|tri| predicate(tri.color))
}

pub(super) fn is_blue(c: [f32; 4]) -> bool {
    c[2] > 0.7 && c[0] < 0.3 && c[1] < 0.6
}

pub(super) fn is_turquoise(c: [f32; 4]) -> bool {
    c[1] > 0.65 && c[2] > 0.65 && c[0] < 0.3
}

pub(super) fn is_green(c: [f32; 4]) -> bool {
    c[1] > 0.65 && c[0] < 0.35 && c[2] < 0.45
}

pub(super) fn is_dark_preview(c: [f32; 4]) -> bool {
    c[0] < 0.3 && c[1] < 0.3 && c[2] < 0.32
}

pub(super) fn expect_status_bar_text(world: &mut ApplicationWorld, expected: &str) {
    let text = super::super::world::squeezed(&world.window_text("##status-bar"));
    let target = super::super::world::squeezed(expected);
    assert!(
        text.contains(&target),
        "expected status bar to contain {expected:?}, saw {text:?}"
    );
}

pub(super) fn expect_placing_stage(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .copy_components
        .expect("expected Copy Components active in Placing stage");
    assert_eq!(state.stage, GuiCopyComponentsStage::Placing);
    assert!(state.placement_preview_active);
}
