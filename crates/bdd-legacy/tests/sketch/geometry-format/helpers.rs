// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI and viewport helpers for `features/sketch/geometry-format`.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_api::types::{OVERRIDE_COLOR_SOURCE, SketchEntityFormat};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
};
use std::cell::RefCell;

#[path = "dialog_helpers.rs"]
mod dialog_helpers;
pub(super) use dialog_helpers::{
    browse_and_open_lin, copy_browser_environment, load_and_apply_border, navigate_browse_to_dir,
};

thread_local! {
    static OBSERVED_TEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

pub(super) fn set_observed_text(text: String) {
    OBSERVED_TEXT.with(|slot| *slot.borrow_mut() = text);
}

pub(super) fn get_observed_text() -> String {
    OBSERVED_TEXT.with(|slot| slot.borrow().clone())
}

pub(super) const FORMAT_WIN: &str = "##ribbon-additional-Format";
pub(super) const SELECT_LT_WIN: &str = "Select Line Type";
pub(super) const LOAD_LT_WIN: &str = "Load Line Types";
pub(super) const BROWSE_LT_WIN: &str = "Open Line Type File";
pub(super) const COLOR_WIN: &str = "Color";

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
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
    ]);
    world.pump(vec![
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
    ]);
    world.pump(Vec::new());
}

pub(super) fn wheel_at(world: &mut ApplicationWorld, position: [i32; 2], delta_y: f32) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Wheel {
            notches: delta_y as i32,
            position,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
    let anchor = world.sketch_pixel_of([1.5, 1.0]);
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Zoom {
            factor: 0.15,
            anchor: Some(anchor),
        })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_geometry_format_fixture(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/geometry-format/line-circles-71dof.opd");
    let copy = world.scratch_folder().join("line-circles-71dof.opd");
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} to {copy:?}: {err}"));
    world.saved_path = Some(copy.clone());
    world.open_fixture(&copy);
    world.previous_document = Some(world.active_id());
    edit_sketch1(world);
    world.expect_ready();
}

pub(super) fn edit_sketch1(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        let sketch = diagnostics::pointer_pixels(world.run("Sketch1").center());
        synthetic_right_click(world, sketch);
        if world.text().contains("EditSketch") {
            let pos = diagnostics::pointer_pixels(world.run("Edit Sketch").center());
            synthetic_click(world, pos);
        }
        if world.app().owner.active_sketch_edit().is_some() {
            break;
        }
    }
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected Sketch1 active for editing"
    );
    fit_view(world);
}

pub(super) fn upper_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    world
        .edited_geometry()
        .lines()
        .first()
        .expect("expected upper line in fixture")
        .id
}

pub(super) fn upper_circle_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .circles()
        .iter()
        .max_by(|a, b| {
            let ya = geometry.point(a.center).unwrap().position[1];
            let yb = geometry.point(b.center).unwrap().position[1];
            ya.total_cmp(&yb)
        })
        .expect("expected upper circle")
        .id
}

pub(super) fn lower_circle_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    geometry
        .circles()
        .iter()
        .min_by(|a, b| {
            let ya = geometry.point(a.center).unwrap().position[1];
            let yb = geometry.point(b.center).unwrap().position[1];
            ya.total_cmp(&yb)
        })
        .expect("expected lower circle")
        .id
}

pub(super) fn selected_entities(world: &mut ApplicationWorld) -> Vec<SketchEntityId> {
    let edit = world.app().owner.active_sketch_edit().expect("active edit");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch)
        .into_iter()
        .filter_map(|pick| match pick.target() {
            SketchPickTarget::Entity(id) => Some(id),
            _ => None,
        })
        .collect()
}

pub(super) fn select_circle(world: &mut ApplicationWorld, id: SketchEntityId) {
    let geometry = world.edited_geometry();
    let circle = geometry
        .circles()
        .iter()
        .find(|c| c.id == id)
        .copied()
        .expect("circle");
    let center = geometry.point(circle.center).unwrap().position;
    for angle in [
        0.0_f64,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
        -std::f64::consts::FRAC_PI_2,
    ] {
        let pt = [
            center[0] + circle.radius * angle.cos(),
            center[1] + circle.radius * angle.sin(),
        ];
        let px = world.sketch_pixel_of(pt);
        synthetic_click(world, px);
        if selected_entities(world) == vec![id] {
            return;
        }
    }
    assert_eq!(
        selected_entities(world),
        vec![id],
        "expected circle {id:?} selected"
    );
}

pub(super) fn select_line(world: &mut ApplicationWorld, id: SketchEntityId) {
    let geometry = world.edited_geometry();
    let line = geometry
        .lines()
        .iter()
        .find(|l| l.id == id)
        .copied()
        .expect("line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    for t in [0.5, 0.35, 0.65] {
        let pt = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let px = world.sketch_pixel_of(pt);
        synthetic_click(world, px);
        if selected_entities(world) == vec![id] {
            return;
        }
    }
    assert_eq!(
        selected_entities(world),
        vec![id],
        "expected line {id:?} selected"
    );
}

pub(super) fn clear_selection(world: &mut ApplicationWorld) {
    let bounds = world.viewport_bounds();
    let empty = [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + 40) as i32,
    ];
    for _ in 0..3 {
        synthetic_click(world, empty);
        if selected_entities(world).is_empty() && diagnostics::window_geometry(FORMAT_WIN).is_none()
        {
            return;
        }
    }
}

fn ensure_format_panel_visible(world: &mut ApplicationWorld) {
    if world
        .frame
        .runs
        .iter()
        .any(|run| run.text == "Construction")
    {
        return;
    }
    if let Some(format) = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "Format")
        .cloned()
    {
        let at = diagnostics::pointer_pixels(format.center());
        synthetic_click(world, at);
    }
}

pub(super) fn expand_format_panel(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(FORMAT_WIN).is_some() {
        return;
    }
    ensure_format_panel_visible(world);
    for _ in 0..3 {
        let format_run = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| run.text == "FORMAT")
            .cloned()
            .unwrap_or_else(|| panic!("expected FORMAT title in {:?}", world.text()));
        let arrow =
            diagnostics::pointer_pixels([format_run.maximum[0] + 8., format_run.center()[1]]);
        synthetic_click(world, arrow);
        if diagnostics::window_geometry(FORMAT_WIN).is_some() {
            return;
        }
        let title = diagnostics::pointer_pixels(format_run.center());
        synthetic_click(world, title);
        if diagnostics::window_geometry(FORMAT_WIN).is_some() {
            return;
        }
    }
    assert!(
        diagnostics::window_geometry(FORMAT_WIN).is_some(),
        "expected Format expansion window to open; visible text: {:?}",
        world.text()
    );
}

pub(super) fn compact(label: &str) -> String {
    label.replace(' ', "")
}

pub(super) fn has_text(haystack: &str, needle: &str) -> bool {
    compact(haystack).contains(&compact(needle))
}

pub(super) fn format_combo_pixel(world: &ApplicationWorld, label: &str) -> [i32; 2] {
    let index = match label {
        "Line Type" => 0,
        "Color" => 1,
        "Line Weight" => 2,
        other => panic!("unknown Format combo label {other:?}"),
    };
    let list = diagnostics::window_draw_list(FORMAT_WIN).expect("expected Format expansion window");
    let mut runs: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == list && run.text != "Pin" && run.text != "Format")
        .collect();
    runs.sort_by(|a, b| a.center()[1].total_cmp(&b.center()[1]));
    let target = runs
        .get(index)
        .unwrap_or_else(|| panic!("expected combo {index} ({label}) in Format window"));
    diagnostics::pointer_pixels(target.center())
}

pub(super) fn open_format_combo(world: &mut ApplicationWorld, label: &str) {
    expand_format_panel(world);
    let pos = format_combo_pixel(world, label);
    synthetic_click(world, pos);
}

pub(super) fn pick_popup_item(world: &mut ApplicationWorld, item: &str) {
    let needle = compact(item);
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| r.text == needle)
        .or_else(|| {
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|r| r.text.contains(&needle))
        })
        .cloned()
        .unwrap_or_else(|| panic!("expected popup item {item:?} in {:?}", world.text()));
    let target = diagnostics::pointer_pixels(run.center());
    synthetic_click(world, target);
}

pub(super) fn choose_format_color(world: &mut ApplicationWorld, color_name: &str) {
    open_format_combo(world, "Color");
    pick_popup_item(world, color_name);
}

pub(super) fn choose_format_line_type(world: &mut ApplicationWorld, line_type_name: &str) {
    open_format_combo(world, "Line Type");
    pick_popup_item(world, line_type_name);
}

pub(super) fn choose_format_line_weight(world: &mut ApplicationWorld, weight_label: &str) {
    open_format_combo(world, "Line Weight");
    let needle = compact(weight_label);
    if !world.shows(&needle) {
        let anchor = format_combo_pixel(world, "Line Weight");
        let popup_pos = [anchor[0], anchor[1] + 50];
        for _ in 0..48 {
            wheel_at(world, popup_pos, -1.0);
            if world.shows(&needle) {
                wheel_at(world, popup_pos, -1.0);
                break;
            }
        }
    }
    pick_popup_item(world, weight_label);
}

pub(super) fn toggle_show_format(world: &mut ApplicationWorld) {
    ensure_format_panel_visible(world);
    let btn = diagnostics::pointer_pixels(world.run("Show Format").center());
    synthetic_click(world, btn);
}

pub(super) fn entity_format_of(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
) -> Option<SketchEntityFormat> {
    world
        .edited_geometry()
        .entity_format(id)
        .expect("valid entity")
        .cloned()
}

pub(super) fn expect_entity_rgb(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    rgb: Option<[u8; 3]>,
) {
    let fmt = entity_format_of(world, id);
    let actual = fmt
        .as_ref()
        .filter(|f| f.override_color.source == OVERRIDE_COLOR_SOURCE)
        .map(|f| [f.override_color.r, f.override_color.g, f.override_color.b]);
    assert_eq!(actual, rgb, "unexpected color override for entity {id:?}");
}

pub(super) fn expect_entity_line_type(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    expected: &str,
) {
    let actual = entity_format_of(world, id)
        .map(|f| f.line_type.0.to_string())
        .unwrap_or_default();
    assert!(
        actual.eq_ignore_ascii_case(expected),
        "expected line type {expected:?} for entity {id:?}, got {actual:?}"
    );
}

pub(super) fn expect_entity_weight(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    expected: Option<f64>,
) {
    let actual = entity_format_of(world, id)
        .filter(|f| f.line_weight > 0.0)
        .map(|f| f.line_weight);
    match (actual, expected) {
        (None, None) => {}
        (Some(a), Some(b)) if (a - b).abs() < 1e-3 => {}
        _ => panic!("expected weight {expected:?} for entity {id:?}, got {actual:?}"),
    }
}

pub(super) fn expect_format_fields(
    world: &ApplicationWorld,
    line_type: &str,
    color: &str,
    weight: &str,
) {
    let text = world.window_text(FORMAT_WIN);
    assert!(
        has_text(&text, line_type) && has_text(&text, color) && has_text(&text, weight),
        "expected Format fields ({line_type}, {color}, {weight}), got {text:?}"
    );
}

pub(super) fn click_window_button(world: &mut ApplicationWorld, window: &str, label: &str) {
    let needle = compact(label);
    let pos = diagnostics::pointer_pixels(world.run_in_window(window, &needle).center());
    synthetic_click(world, pos);
}
