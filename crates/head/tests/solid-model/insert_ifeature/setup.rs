// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Insert iFeature scenarios (#3918).
use super::super::super::*;
use oblikovati_automation::{pocket_rectangular_2_fillets_package, write_ifeature_file};
use oblikovati_viewport::{
    ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation, ViewportPhysicalKey,
};

pub(super) const OPEN_WINDOW: &str = "Open";
pub(super) const INSERT_WINDOW: &str = "Insert iFeature";
pub(super) const ERROR_WINDOW: &str = "Insert iFeature Error";
pub(super) const POCKET_FILE: &str = "Pocket_rectangular_2_fillets.oif";

pub(super) fn write_pocket_ifeature_fixture(world: &mut ApplicationWorld) {
    let path = world.scratch_folder().join(POCKET_FILE);
    let package = pocket_rectangular_2_fillets_package();
    write_ifeature_file(&path, &package).expect("write Pocket_rectangular_2_fillets.oif");
}

pub(super) fn open_via_3d_model_command_search(world: &mut ApplicationWorld) {
    let modifiers = ViewportModifiers {
        control: true,
        shift: true,
        ..Default::default()
    };
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::P,
            layout_key: ViewportPhysicalKey::P,
            pressed: true,
            modifiers,
            command: None,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::P,
        layout_key: ViewportPhysicalKey::P,
        pressed: false,
        modifiers: ViewportModifiers::default(),
        command: None,
    })]);
    world.pump(Vec::new());
    world.type_text("Insert iFeature");
    world.pump(Vec::new());
    let row = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            world.frame.is_popup_row(run)
                && run.text.contains("InsertiFeature")
                && run.text.contains("3DModel")
        })
        .unwrap_or_else(|| {
            panic!(
                "expected Insert iFeature (3D Model) in command search popup, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(OPEN_WINDOW).is_some(),
        "expected Open dialog after invoking Insert iFeature, saw {}",
        world.text()
    );
}

pub(super) fn select_file_in_open_dialog(world: &mut ApplicationWorld, file_name: &str) {
    let needle = super::super::super::world::squeezed(file_name);
    let (pos, size) = super::super::super::diagnostics::window_geometry(OPEN_WINDOW)
        .unwrap_or_else(|| panic!("expected {OPEN_WINDOW} window"));
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            x >= pos[0]
                && x <= pos[0] + size[0]
                && y >= pos[1]
                && y <= pos[1] + size[1]
                && run.text.contains(&needle)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected {file_name:?} in {OPEN_WINDOW}, saw {}",
                world.window_text(OPEN_WINDOW)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_window_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let (pos, size) = super::super::super::diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected {window} window"));
    let center = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            let [x, y] = run.center();
            x >= pos[0]
                && x <= pos[0] + size[0]
                && y >= pos[1]
                && y <= pos[1] + size[1]
                && run.text == squeezed
        })
        .unwrap_or_else(|| {
            panic!(
                "expected button {label:?} in {window}, saw {}",
                world.window_text(window)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_and_choose_pocket_file(world: &mut ApplicationWorld) {
    open_via_3d_model_command_search(world);
    select_file_in_open_dialog(world, POCKET_FILE);
    click_window_button(world, OPEN_WINDOW, "Open");
    assert!(
        super::super::super::diagnostics::window_geometry(INSERT_WINDOW).is_some(),
        "expected Insert iFeature wizard after opening {POCKET_FILE}, saw {}",
        world.text()
    );
}

pub(super) fn select_top_planar_face(world: &mut ApplicationWorld) {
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
    // Top planar face of body-properties-start.opd at z = 2.0 cm, x in [-4, 0], y in [-2.5, 0].
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [-2.0, -1.25, 2.0])
        .expect("project top planar face center");
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}
