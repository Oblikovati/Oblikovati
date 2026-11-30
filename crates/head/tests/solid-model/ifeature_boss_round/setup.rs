// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for iFeature Boss Round scenarios (#3918).
use super::super::super::*;
use oblikovati_viewport::{
    ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation, ViewportPhysicalKey,
};

pub(super) const INSERT_WINDOW: &str = "Insert iFeature";
pub(super) const ERROR_WINDOW: &str = "Insert iFeature Error";

pub(super) fn open_command_search_for_boss_round(world: &mut ApplicationWorld) {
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
    world.type_text("Boss_round");
    world.pump(Vec::new());
}

pub(super) fn find_boss_round_popup_row(world: &ApplicationWorld) -> Option<[f32; 2]> {
    world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            world.frame.is_popup_row(run)
                && (run.text.contains("Boss_round") || run.text.contains("Bossround"))
                && run.text.contains("Catalog")
        })
        .map(|run| run.center())
}

pub(super) fn select_boss_round_from_command_search(world: &mut ApplicationWorld) {
    if find_boss_round_popup_row(world).is_none() {
        open_command_search_for_boss_round(world);
    }
    let row = find_boss_round_popup_row(world).unwrap_or_else(|| {
        panic!(
            "expected Boss_round in command search popup, saw {}",
            world.text()
        )
    });
    world.click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(INSERT_WINDOW).is_some(),
        "expected Insert iFeature wizard after selecting Boss_round, saw {}",
        world.text()
    );
}

pub(super) fn select_40x30_planar_end_face(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([340, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
    let doc = world.active_id();
    let candidates = {
        let app = world.app();
        let ws = app.owner.documents().workspace();
        let session = ws.session(doc).unwrap();
        let guid = ws.identity(doc).unwrap().internal_name;
        let eval = app.owner.part_scenes_current(doc).unwrap();
        let mut pts = Vec::new();
        for body in eval.ordered_bodies() {
            for fkey in body.face_reference_keys(session.history(), guid).unwrap() {
                let Ok(plane) = body.face_plane(session.history(), guid, &fkey) else {
                    continue;
                };
                if plane.normal()[2].abs() > 0.9
                    && let Ok(center) = body.face_bounds_center(session.history(), guid, &fkey)
                {
                    pts.push(center);
                }
            }
        }
        pts.sort_by(|a, b| b[2].total_cmp(&a[2]));
        pts
    };
    let before = world
        .state()
        .insert_ifeature_pick
        .as_ref()
        .map_or(0, |p| p.sequence);
    for center in candidates {
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, center) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world
            .state()
            .insert_ifeature_pick
            .as_ref()
            .is_some_and(|p| p.sequence > before)
        {
            return;
        }
    }
    panic!("expected clicking 40x30 planar end face to satisfy Boss_round Sketch Plane pick");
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

pub(super) fn enter_size_field(world: &mut ApplicationWorld, row_label: &str, value: &str) {
    let squeezed = super::super::super::world::squeezed(row_label);
    let (pos, size) = super::super::super::diagnostics::window_geometry(INSERT_WINDOW)
        .unwrap_or_else(|| panic!("expected {INSERT_WINDOW} window"));
    let label_run = world
        .frame
        .runs
        .iter()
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
                "expected size row {row_label:?} in {INSERT_WINDOW}, saw {}",
                world.window_text(INSERT_WINDOW)
            )
        });
    let input_pos = [pos[0] + 200.0, label_run.center()[1]];
    let pt = super::super::super::diagnostics::pointer_pixels(input_pos);
    world.click(pt);
    world.pump(Vec::new());
    let ctrl = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::A,
        layout_key: ViewportPhysicalKey::A,
        pressed: true,
        modifiers: ctrl,
        command: None,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::A,
        layout_key: ViewportPhysicalKey::A,
        pressed: false,
        modifiers: ViewportModifiers::default(),
        command: None,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::Backspace,
        layout_key: ViewportPhysicalKey::Backspace,
        pressed: true,
        modifiers: ViewportModifiers::default(),
        command: None,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::Backspace,
        layout_key: ViewportPhysicalKey::Backspace,
        pressed: false,
        modifiers: ViewportModifiers::default(),
        command: None,
    })]);
    world.type_text(value);
    world.pump(Vec::new());
    world.pump(Vec::new());
}
