// SPDX-License-Identifier: GPL-2.0-only
//! Native Xvfb tests for sketch context-menu Delete and Model Browser Delete key (#4226).
use super::*;
use crate::{HeadSketchWork, HeadWork};
use oblikovati_gui::{GuiOriginPlaneKind, GuiSpatialSketchAction};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportPhysicalKey,
};

fn native_click(world: &mut ApplicationWorld, label: &str) {
    let at = diagnostics::pointer_pixels(world.run(label).center());
    world.desktop_click(at);
    settle(world);
}

fn native_ctrl_click(world: &mut ApplicationWorld, label: &str) {
    let position = diagnostics::pointer_pixels(world.run(label).center());
    let control = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: control,
    })]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers: control,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers: control,
        }),
    ]);
    settle(world);
}

fn native_right_click(world: &mut ApplicationWorld, label: &str) {
    let at = diagnostics::pointer_pixels(world.run(label).center());
    world.desktop_right_click(at);
    settle(world);
}

fn press_delete(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Delete, false);
    settle(world);
}

fn press_undo(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Key {
        key: ViewportKey::Undo,
        pressed: true,
    })]);
    settle(world);
}

fn add_unused_2d_sketch(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .start_sketch_on_plane_from_gui(GuiOriginPlaneKind::Xy)
        .unwrap();
    world.app().owner.edit_sketch_from_gui(false).unwrap();
    settle(world);
}

fn add_unused_3d_sketch(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::Start)
        .unwrap();
    world
        .app()
        .owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::Finish)
        .unwrap();
    settle(world);
}

#[test]
fn native_sketch_context_menu_deletes_2d_and_3d_sketches_and_undoes() {
    let mut world = ApplicationWorld::new();
    world.add_part();
    add_unused_2d_sketch(&mut world);
    add_unused_3d_sketch(&mut world);
    assert_eq!(world.state().browser.unwrap().sketches.len(), 2);

    // Right-click 2D sketch -> Delete -> Undo.
    native_right_click(&mut world, "Sketch1");
    assert!(world.run_is_enabled("Delete"));
    native_click(&mut world, "Delete");
    let remaining: Vec<_> = world
        .state()
        .browser
        .unwrap()
        .sketches
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(remaining, ["3D Sketch1"]);
    press_undo(&mut world);
    assert_eq!(world.state().browser.unwrap().sketches.len(), 2);

    // Right-click 3D sketch -> Delete -> Undo.
    native_right_click(&mut world, "3D Sketch1");
    assert!(world.run_is_enabled("Delete"));
    native_click(&mut world, "Delete");
    let remaining: Vec<_> = world
        .state()
        .browser
        .unwrap()
        .sketches
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(remaining, ["Sketch1"]);
    press_undo(&mut world);
    assert_eq!(world.state().browser.unwrap().sketches.len(), 2);
    world.close();
}

#[test]
fn native_delete_key_deletes_selected_sketch_feature_and_multi_selection() {
    let mut world = ApplicationWorld::new();
    open_block(&mut world);
    let feature_name = single_extrusion_name(&mut world);
    add_unused_2d_sketch(&mut world);
    assert_eq!(world.state().browser.unwrap().features.len(), 1);
    assert_eq!(world.state().browser.unwrap().sketches.len(), 2);

    // Delete key on a selected sketch.
    native_click(&mut world, "Sketch1");
    press_delete(&mut world);
    assert_eq!(world.state().browser.unwrap().sketches.len(), 1);
    press_undo(&mut world);
    assert_eq!(world.state().browser.unwrap().sketches.len(), 2);

    // Delete key on a selected feature.
    native_click(&mut world, &feature_name);
    press_delete(&mut world);
    assert!(world.state().browser.unwrap().features.is_empty());
    assert_eq!(world.state().browser.unwrap().sketches.len(), 2);
    press_undo(&mut world);
    assert_eq!(world.state().browser.unwrap().features.len(), 1);

    // Delete key on multiple selected sketches and features (Ctrl+click).
    native_click(&mut world, &feature_name);
    native_ctrl_click(&mut world, "Sketch1");
    let browser = world.state().browser.unwrap();
    assert_eq!(browser.selected_features.len(), 1);
    assert_eq!(browser.selected_sketches.len(), 1);
    press_delete(&mut world);
    let after = world.state().browser.unwrap();
    assert!(after.features.is_empty());
    assert_eq!(after.sketches.len(), 1);
    press_undo(&mut world);
    let restored = world.state().browser.unwrap();
    assert_eq!(restored.features.len(), 1);
    assert_eq!(restored.sketches.len(), 2);
    world.close();
}

#[test]
fn native_delete_key_on_origin_plane_and_axis_does_not_delete() {
    let mut world = ApplicationWorld::new();
    open_block(&mut world);
    for label in ["YZ Plane", "X Axis"] {
        native_click(&mut world, label);
        press_delete(&mut world);
        let _ = world.run(label);
        let browser = world.state().browser.unwrap();
        assert_eq!(browser.features.len(), 1);
        assert_eq!(browser.sketches.len(), 1);
    }
    world.close();
}
