// SPDX-License-Identifier: GPL-2.0-only
//! Fixture loading and native UI helpers for `features/sketch/dimension-settings`.
use super::super::super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

pub(super) const PROPS_WIN: &str = "Dimension Properties";
pub(super) const CONSTRAINT_WIN: &str = "Constraint Settings";

#[derive(Default)]
pub(super) struct DimSettingsState {
    pub last_dim_name: String,
    pub recorded_fractional_before: Option<String>,
}

thread_local! {
    static STATE: RefCell<DimSettingsState> = RefCell::new(DimSettingsState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut DimSettingsState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|s| *s = DimSettingsState::default());
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-settings/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_dim_settings_fixture(world: &mut ApplicationWorld, fixture: String, sketch: String) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-settings")
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|e| panic!("fixture {source:?}: expected readable Part: {e}"));
    world.open_fixture(&path);
    world.app().owner.set_decimal_comma(false);
    enter_sketch(world, &sketch);
}

#[given("the application uses a metric decimal-comma display locale")]
fn enable_metric_decimal_comma(world: &mut ApplicationWorld) {
    world.app().owner.set_decimal_comma(true);
    world.pump(Vec::new());
}

#[given("the user opens Dimension Properties for d50")]
fn given_open_props_d50(world: &mut ApplicationWorld) {
    open_props_for(world, "d50");
}

fn enter_sketch(world: &mut ApplicationWorld, sketch: &str) {
    for _ in 0..20 {
        if win_has(world, "Model", sketch) {
            break;
        }
        world.pump(Vec::new());
    }
    let center = world.run_in_window("Model", sketch).center();
    let pos = diagnostics::pointer_pixels(center);
    hover(world, pos);
    world.double_click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.7 });
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn left_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let mods = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers: mods,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers: mods,
        }),
    ]);
}

pub(super) fn right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let mods = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers: mods,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers: mods,
        }),
    ]);
}

pub(super) fn hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
}

pub(super) fn all_annotations(world: &mut ApplicationWorld) -> Vec<crate::HeadDimensionAnnotation> {
    world.pump(Vec::new());
    world
        .app()
        .owner
        .sketch_dimension_annotations()
        .expect("sketch dimension annotations")
        .labels
}

pub(super) fn annotation_by_param(
    world: &mut ApplicationWorld,
    param_name: &str,
) -> crate::HeadDimensionAnnotation {
    all_annotations(world)
        .into_iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == param_name))
        .unwrap_or_else(|| panic!("expected dimension annotation for {param_name:?}"))
}

pub(super) fn annotation_text_for(world: &mut ApplicationWorld, param_name: &str) -> String {
    annotation_by_param(world, param_name).text
}

pub(super) fn open_props_for(world: &mut ApplicationWorld, param_name: &str) {
    with_state(|s| s.last_dim_name = param_name.to_owned());
    world.pump(vec![ViewportEvent::Focus(true)]);
    for attempt in 0..5 {
        if attempt > 0 {
            world.key(ViewportPhysicalKey::Escape, false);
            world.pump(Vec::new());
            let ann = annotation_by_param(world, param_name);
            let anchor = world.sketch_pixel_of(ann.position);
            let _ = world.app().window.native.view.navigate(
                oblikovati_viewport::ViewportNavigation::Zoom {
                    factor: 0.35,
                    anchor: Some(anchor),
                },
            );
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
        let ann = annotation_by_param(world, param_name);
        let pos = world.sketch_pixel_of(ann.position);
        hover(world, pos);
        world.pump(Vec::new());
        right_click(world, pos);
        for _ in 0..4 {
            if world
                .frame
                .runs
                .iter()
                .any(|r| r.text.replace(' ', "") == "DimensionProperties")
            {
                break;
            }
            world.pump(Vec::new());
        }
        if let Some(run) = world
            .frame
            .runs
            .iter()
            .find(|r| r.text.replace(' ', "") == "DimensionProperties")
            .cloned()
        {
            left_click(world, diagnostics::pointer_pixels(run.center()));
            for _ in 0..6 {
                world.pump(Vec::new());
                if diagnostics::window_geometry(PROPS_WIN).is_some() {
                    return;
                }
            }
        }
    }
    assert!(
        diagnostics::window_geometry(PROPS_WIN).is_some(),
        "expected Dimension Properties dialog to open for {param_name:?}"
    );
}

pub(super) fn win_has(world: &ApplicationWorld, win: &str, needle: &str) -> bool {
    let haystack = world.window_text(win).replace(' ', "");
    let wanted = needle.replace(' ', "");
    haystack.contains(&wanted)
}

pub(super) fn props_has(world: &ApplicationWorld, needle: &str) -> bool {
    win_has(world, PROPS_WIN, needle)
}

pub(super) fn runs_in_window(
    world: &ApplicationWorld,
    title: &str,
) -> Vec<diagnostics::RenderedRun> {
    let (position, size) = diagnostics::window_geometry(title)
        .unwrap_or_else(|| panic!("expected a window {title:?}"));
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let c = run.center();
            c[0] >= position[0]
                && c[0] <= position[0] + size[0]
                && c[1] >= position[1]
                && c[1] <= position[1] + size[1]
        })
        .cloned()
        .collect()
}

pub(super) fn find_run_in_window(
    world: &ApplicationWorld,
    win: &str,
    label: &str,
) -> diagnostics::RenderedRun {
    let wanted = label.replace(' ', "");
    runs_in_window(world, win)
        .into_iter()
        .find(|r| r.text.replace(' ', "") == wanted)
        .unwrap_or_else(|| {
            panic!(
                "expected {label:?} in window {win:?}, got {:?}",
                world.window_text(win)
            )
        })
}

pub(super) fn find_any_run(world: &ApplicationWorld, label: &str) -> diagnostics::RenderedRun {
    let wanted = label.replace(' ', "");
    world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| r.text.replace(' ', "") == wanted)
        .cloned()
        .unwrap_or_else(|| panic!("expected rendered run {label:?}"))
}

pub(super) fn click_props_button(world: &mut ApplicationWorld, label: &str) {
    let pos = diagnostics::pointer_pixels(find_run_in_window(world, PROPS_WIN, label).center());
    left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    if label == "Cancel" {
        for _ in 0..4 {
            if diagnostics::window_geometry(PROPS_WIN).is_none() {
                break;
            }
            world.pump(Vec::new());
        }
    }
}

pub(super) fn select_props_combo(world: &mut ApplicationWorld, combo_label: &str, choice: &str) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    let label_run = find_run_in_window(world, PROPS_WIN, combo_label);
    let combo_pos =
        diagnostics::pointer_pixels([label_run.minimum[0] - 48.0, label_run.center()[1]]);
    left_click(world, combo_pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let choice_pos = diagnostics::pointer_pixels(find_any_run(world, choice).center());
    left_click(world, choice_pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_props_input(world: &mut ApplicationWorld, field_label: &str, text: &str) {
    let label_run = find_run_in_window(world, PROPS_WIN, field_label);
    let input_pos =
        diagnostics::pointer_pixels([label_run.minimum[0] - 48.0, label_run.center()[1]]);
    world.pump(vec![ViewportEvent::Focus(true)]);
    left_click(world, input_pos);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    for ch in text.chars() {
        let mut buf = [0u8; 4];
        world.type_text(ch.encode_utf8(&mut buf));
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

pub(super) fn assert_apply_disabled(world: &ApplicationWorld) {
    let run = find_run_in_window(world, PROPS_WIN, "Apply");
    assert_ne!(run.alpha, u8::MAX, "expected Apply button to be disabled");
}

pub(super) fn assert_apply_enabled(world: &ApplicationWorld) {
    let run = find_run_in_window(world, PROPS_WIN, "Apply");
    assert_eq!(run.alpha, u8::MAX, "expected Apply button to be enabled");
}

pub(super) fn click_sign_button_for(world: &mut ApplicationWorld, row_label: &str) {
    let row_y = find_run_in_window(world, PROPS_WIN, row_label).center()[1];
    let sign_pos = diagnostics::pointer_pixels(
        runs_in_window(world, PROPS_WIN)
            .into_iter()
            .filter(|r| matches!(r.text.trim(), "+" | "-"))
            .min_by(|a, b| {
                (a.center()[1] - row_y)
                    .abs()
                    .total_cmp(&(b.center()[1] - row_y).abs())
            })
            .unwrap_or_else(|| panic!("expected +/- sign button on {row_label} row"))
            .center(),
    );
    left_click(world, sign_pos);
    world.pump(Vec::new());
}

pub(super) fn sign_text_for(world: &ApplicationWorld, row_label: &str) -> String {
    let row_y = find_run_in_window(world, PROPS_WIN, row_label).center()[1];
    runs_in_window(world, PROPS_WIN)
        .into_iter()
        .filter(|r| matches!(r.text.trim(), "+" | "-"))
        .min_by(|a, b| {
            (a.center()[1] - row_y)
                .abs()
                .total_cmp(&(b.center()[1] - row_y).abs())
        })
        .unwrap_or_else(|| panic!("expected +/- sign button on {row_label} row"))
        .text
        .trim()
        .to_owned()
}

pub(super) fn select_evaluated_size(world: &mut ApplicationWorld, label: &str) {
    let eval_y = find_run_in_window(world, PROPS_WIN, "Evaluated Size").center()[1];
    let wanted = label.replace(' ', "");
    let run = runs_in_window(world, PROPS_WIN)
        .into_iter()
        .filter(|r| r.text.replace(' ', "") == wanted)
        .min_by(|a, b| {
            (a.center()[1] - eval_y)
                .abs()
                .total_cmp(&(b.center()[1] - eval_y).abs())
        })
        .unwrap_or_else(|| panic!("expected evaluated-size radio {label:?}"));
    let pos = diagnostics::pointer_pixels(run.center());
    left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}
