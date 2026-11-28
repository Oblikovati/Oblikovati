// SPDX-License-Identifier: GPL-2.0-only
//! Shared native Wayland BDD helpers for Part Modify Move Bodies scenarios (#3918).
use super::super::super::*;
use oblikovati_api::wire::MassPropertiesArgs;
use oblikovati_gui::GuiMoveBodyPreview;
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

pub(super) const MOVE_WINDOW: &str = "Move Bodies";

pub(super) fn open_fixture_copy(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world
        .scratch_folder()
        .join(source.file_name().expect("expected fixture filename"));
    std::fs::copy(&source, &copy).unwrap_or_else(|e| {
        panic!(
            "copy fixture {} -> {}: {e}",
            source.display(),
            copy.display()
        )
    });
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

pub(super) fn open_move_bodies_from_expanded_modify(world: &mut ApplicationWorld) {
    if !world.shows("Modify") {
        world.click_text("3D Model");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Modify");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let run = world
        .run_in_window("##ribbon-additional-PartModify", "MoveBodies")
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(MOVE_WINDOW).is_some(),
        "expected Move Bodies dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn click_move_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(MOVE_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn control_enabled(world: &ApplicationWorld, label: &str) -> bool {
    let squeezed = super::super::super::world::squeezed(label);
    world.run_is_enabled(&squeezed)
}

pub(super) fn body_centroid_mm(world: &mut ApplicationWorld) -> [f64; 3] {
    let props = oblikovati_api::client::Client::new(world.app().owner.document_host())
        .analysis()
        .mass_properties(&MassPropertiesArgs::default())
        .expect("mass_properties for active part");
    [
        props.centroid_x_mm,
        props.centroid_y_mm,
        props.centroid_z_mm,
    ]
}

pub(super) fn select_cylindrical_body_in_viewport(world: &mut ApplicationWorld) {
    let centroid_mm = body_centroid_mm(world);
    let point_cm = [
        centroid_mm[0] / 10.0,
        centroid_mm[1] / 10.0,
        centroid_mm[2] / 10.0,
    ];
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([260, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point_cm)
        .unwrap_or_else(|e| panic!("model_pixel({point_cm:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        world.state().selected_body_key.is_some(),
        "expected viewport click at {point_cm:?} to select cylindrical body"
    );
}

pub(super) fn replace_field_under_label(world: &mut ApplicationWorld, label: &str, value: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let run = world.run_in_window(MOVE_WINDOW, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(MOVE_WINDOW)
        .expect("expected Move Bodies window geometry");
    let pt = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.68,
        run.center()[1],
    ]);
    world.click(pt);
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

pub(super) fn reopen_move1(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Move1").center();
    world.double_click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    if super::super::super::diagnostics::window_geometry(MOVE_WINDOW).is_none() {
        let row = world.run_in_window("Model", "Move1").center();
        world.right_click(super::super::super::diagnostics::pointer_pixels(row));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let edit = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| world.frame.is_popup_row(run) && run.text == "EditFeature")
            .unwrap_or_else(|| panic!("expected EditFeature for Move1, saw {}", world.text()))
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(edit));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        super::super::super::diagnostics::window_geometry(MOVE_WINDOW).is_some(),
        "expected Move Bodies dialog to reopen for Move1, saw {}",
        world.text()
    );
}

pub(super) fn assert_move_preview_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .move_body_preview
        .expect("expected move_body_preview");
    assert_eq!(preview.result, GuiMoveBodyPreview::Ready);
}
