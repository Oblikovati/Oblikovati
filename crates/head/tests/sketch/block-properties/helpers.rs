// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI, fixture, and verification helpers for `features/sketch/block-properties`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_api::types::OVERRIDE_COLOR_SOURCE;
use oblikovati_model::document_sketch::SketchBlockInstance;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportNavigation, ViewportPhysicalKey,
};
use std::cell::RefCell;

pub(super) const PROPS_WIN: &str = "Geometry Properties";
pub(super) const COLOR_WIN: &str = "Color";
pub(super) const WARNING_WIN: &str = "Warning";

thread_local! {
    static LAST_TARGET: RefCell<String> = const { RefCell::new(String::new()) };
}

pub(super) fn remember_target(label: &str) {
    LAST_TARGET.with(|slot| *slot.borrow_mut() = label.to_owned());
}

pub(super) fn last_target() -> String {
    LAST_TARGET.with(|slot| slot.borrow().clone())
}

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    for events in [
        vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
        ],
        vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: true,
                position,
                modifiers,
            }),
        ],
        vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: false,
                position,
                modifiers,
            }),
        ],
    ] {
        world.pump(events);
    }
    world.pump(Vec::new());
}

pub(super) fn open_block_fixture(world: &mut ApplicationWorld, relative: &str) {
    let path = scenario_root().join(relative);
    world.open_fixture(&path);
    world.previous_document = Some(world.active_id());
    for _ in 0..4 {
        if world.app().owner.active_sketch_edit().is_some() {
            break;
        }
        let target = diagnostics::pointer_pixels(world.run("Sketch3").center());
        synthetic_right_click(world, target);
        if world.text().contains("EditSketch") {
            let edit = diagnostics::pointer_pixels(world.run("Edit Sketch").center());
            synthetic_click(world, edit);
            settle(world);
        }
    }
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected Sketch3 to be active for {relative}"
    );
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    settle(world);
    world.expect_ready();
}

pub(super) fn open_browser_properties(world: &mut ApplicationWorld, row_label: &str) {
    remember_target(row_label);
    let pos = diagnostics::pointer_pixels(world.run(row_label).center());
    synthetic_right_click(world, pos);
    let prop = diagnostics::pointer_pixels(world.run("Properties").center());
    synthetic_click(world, prop);
    settle(world);
    assert!(
        diagnostics::window_geometry(PROPS_WIN).is_some(),
        "expected {PROPS_WIN} to open for {row_label}"
    );
}

pub(super) fn run_in_win<'a>(
    world: &'a ApplicationWorld,
    window: &str,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let list = diagnostics::window_draw_list(window)
        .unwrap_or_else(|| panic!("expected window {window:?}"));
    let wanted = label.replace(' ', "");
    world
        .frame
        .runs
        .iter()
        .find(|run| run.list == list && run.text.replace(' ', "") == wanted)
        .unwrap_or_else(|| {
            panic!(
                "expected {label:?} in window {window:?}, which shows {:?}",
                world.window_text(window)
            )
        })
}

pub(super) fn open_combo(world: &mut ApplicationWorld, label: &str) {
    let field = run_in_win(world, PROPS_WIN, label).clone();
    let pos = diagnostics::pointer_pixels([field.minimum[0] - 40., field.center()[1]]);
    synthetic_click(world, pos);
}

pub(super) fn choose_combo(world: &mut ApplicationWorld, label: &str, choice: &str) {
    open_combo(world, label);
    let item = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text.replace(' ', "") == choice.replace(' ', ""))
        .unwrap_or_else(|| panic!("expected combo choice {choice:?} in {label}"));
    let pos = diagnostics::pointer_pixels(item.center());
    synthetic_click(world, pos);
    settle(world);
}

pub(super) fn click_props_button(world: &mut ApplicationWorld, label: &str) {
    let pos = diagnostics::pointer_pixels(run_in_win(world, PROPS_WIN, label).center());
    synthetic_click(world, pos);
    settle(world);
}

pub(super) fn click_color_button(world: &mut ApplicationWorld, label: &str) {
    let pos = diagnostics::pointer_pixels(run_in_win(world, COLOR_WIN, label).center());
    synthetic_click(world, pos);
    settle(world);
}

pub(super) fn expect_control_value(world: &ApplicationWorld, label: &str, expected: &str) {
    let list = diagnostics::window_draw_list(PROPS_WIN).expect("expected Geometry Properties");
    let field = run_in_win(world, PROPS_WIN, label);
    let line: String = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.list == list
                && (run.center()[1] - field.center()[1]).abs() < 8.
                && run.maximum[0] <= field.maximum[0]
        })
        .map(|run| run.text.as_str())
        .collect();
    assert!(
        line.contains(&expected.replace(' ', "")),
        "{label} line {line:?}: expected {expected:?}"
    );
}

pub(super) fn scale_value_text(world: &ApplicationWorld) -> String {
    let list = diagnostics::window_draw_list(PROPS_WIN).expect("expected Geometry Properties");
    let label = run_in_win(world, PROPS_WIN, "Scale");
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.list == list
                && (run.center()[1] - label.center()[1]).abs() < 8.
                && run.minimum[0] > label.maximum[0]
        })
        .map(|run| run.text.as_str())
        .collect()
}

pub(super) fn click_scale_checkbox(world: &mut ApplicationWorld) {
    let label = run_in_win(world, PROPS_WIN, "Scale");
    let pos = diagnostics::pointer_pixels([label.minimum[0] - 10., label.center()[1]]);
    synthetic_click(world, pos);
    settle(world);
}

pub(super) fn focus_and_select_scale(world: &mut ApplicationWorld) {
    let label = run_in_win(world, PROPS_WIN, "Scale");
    let pos = diagnostics::pointer_pixels([label.maximum[0] + 40., label.center()[1]]);
    world.click(pos);
    world.key(ViewportPhysicalKey::A, true);
}

pub(super) fn type_text(world: &mut ApplicationWorld, text: &str) {
    world.type_text(text);
    settle(world);
}

pub(super) fn send_physical_key(
    world: &mut ApplicationWorld,
    key: ViewportPhysicalKey,
    command: Option<ViewportKey>,
    modifiers: ViewportModifiers,
) {
    let event = |pressed| {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            pressed,
            command,
            modifiers,
        })
    };
    world.pump(vec![ViewportEvent::Focus(true), event(true)]);
    world.pump(vec![ViewportEvent::Focus(true), event(false)]);
    settle(world);
}

pub(super) fn clear_canvas_selection(world: &mut ApplicationWorld) {
    let bounds = world.viewport_bounds();
    let empty = [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + bounds[3]).saturating_sub(40) as i32,
    ];
    synthetic_click(world, empty);
    settle(world);
}

pub(super) fn block_instance(world: &mut ApplicationWorld, ordinal: u64) -> SketchBlockInstance {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active Sketch3");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch")
        .block_instances()
        .iter()
        .find(|inst| inst.ordinal() == Some(ordinal))
        .cloned()
        .unwrap_or_else(|| panic!("expected Block1:{ordinal}"))
}

pub(super) fn block_definition_color(world: &mut ApplicationWorld, name: &str) -> Option<[u8; 3]> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected active Sketch3");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot()
        .sketches
        .block_definitions()
        .iter()
        .find(|def| def.name() == name)
        .and_then(|def| def.color())
        .map(|c| [c.r, c.g, c.b])
}

pub(super) fn assert_instance_color(
    world: &mut ApplicationWorld,
    ordinal: u64,
    expected: Option<[u8; 3]>,
) {
    let inst = block_instance(world, ordinal);
    let actual = inst
        .color()
        .filter(|c| c.source == OVERRIDE_COLOR_SOURCE)
        .map(|c| [c.r, c.g, c.b]);
    assert_eq!(actual, expected, "Block1:{ordinal} color mismatch");
}

pub(super) fn select_orange_basic_swatch(world: &mut ApplicationWorld) {
    // Orange [255, 128, 64] is index 18 (row 2, col 2) in BASIC_COLORS (8 per row, 22x20 + spacing).
    let heading = world.run("Basic colors").clone();
    let step_x = 22. + 8.;
    let step_y = 20. + 4.;
    let pos = diagnostics::pointer_pixels([
        heading.minimum[0] + 2. * step_x + 11.,
        heading.maximum[1] + 4. + 2. * step_y + 10.,
    ]);
    synthetic_click(world, pos);
    settle(world);
}
