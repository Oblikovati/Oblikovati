// SPDX-License-Identifier: GPL-2.0-only
//! Fixture loading and Wayland-safe UI helpers for `features/sketch/dimension-edit`.
use super::super::super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;
use std::path::PathBuf;

pub(super) const PROPS_WIN: &str = "Dimension Properties";
pub(super) const FAIL_WIN: &str = "Set Dimension and Tolerance Settings";

#[derive(Default)]
pub(super) struct DimEditState {
    pub last_dim_name: String,
    pub saved_doc_path: Option<PathBuf>,
    pub recorded_line_len: Option<f64>,
    pub recorded_expr_text: Option<String>,
    pub baseline_xml: Option<Vec<u8>>,
    pub xml_path: Option<PathBuf>,
}

thread_local! {
    static STATE: RefCell<DimEditState> = RefCell::new(DimEditState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut DimEditState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|s| *s = DimEditState::default());
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/(dimension-edit|dimension-arc-length)/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
pub(super) fn open_dim_edit_fixture(
    world: &mut ApplicationWorld,
    folder: String,
    fixture: String,
    sketch: String,
) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad")
        .join(&folder)
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|e| panic!("fixture {source:?}: expected readable Part: {e}"));
    with_state(|s| s.saved_doc_path = Some(path.clone()));
    world.open_fixture(&path);
    enter_sketch(world, &sketch);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-edit/([a-z0-9-]+)\.opd` is saved as (Part[0-9]+\.opd) and opened$"
)]
pub(super) fn open_saved_part_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    target_name: String,
) {
    reset_state();
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-edit")
        .join(format!("{fixture}.opd"));
    let path = world.scratch_folder().join(&target_name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|e| panic!("fixture {source:?}: expected readable Part: {e}"));
    with_state(|s| s.saved_doc_path = Some(path.clone()));
    world.open_fixture(&path);
    enter_sketch(world, "Sketch1");
}

pub(super) fn enter_sketch(world: &mut ApplicationWorld, sketch: &str) {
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

pub(super) fn annotation_by_param(
    world: &mut ApplicationWorld,
    param_name: &str,
) -> crate::HeadDimensionAnnotation {
    world.pump(Vec::new());
    world
        .app()
        .owner
        .sketch_dimension_annotations()
        .expect("sketch dimension annotations")
        .labels
        .into_iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == param_name))
        .unwrap_or_else(|| panic!("expected dimension annotation for {param_name:?}"))
}

pub(super) fn annotation_pixel_for(world: &mut ApplicationWorld, param_name: &str) -> [i32; 2] {
    let ann = annotation_by_param(world, param_name);
    world.sketch_pixel_of(ann.position)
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
            world.pump(Vec::new());
        }
        if attempt == 2 {
            let _ = world
                .app()
                .window
                .native
                .view
                .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 });
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
        let pos = if attempt >= 3 {
            let ann = annotation_by_param(world, param_name);
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| diagnostics::annotation_run_matches(&run.text, &ann.text))
                .map(|run| diagnostics::pointer_pixels(run.center()))
                .unwrap_or_else(|| world.sketch_pixel_of(ann.position))
        } else {
            annotation_pixel_for(world, param_name)
        };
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
            let menu = diagnostics::pointer_pixels(run.center());
            left_click(world, menu);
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

pub(super) fn select_props_tab(world: &mut ApplicationWorld, tab: &str) {
    let pos = diagnostics::pointer_pixels(find_run_in_window(world, PROPS_WIN, tab).center());
    left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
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
    world.pump(Vec::new());
}

pub(super) fn toggle_props_checkbox(world: &mut ApplicationWorld, label: &str, want_checked: bool) {
    let state = world.state();
    let settings = &state
        .dimension_properties
        .as_ref()
        .expect("Dimension Properties open")
        .document_settings;
    let current = match label {
        "Use Standard Tolerancing Values" => settings.use_standard_tolerances,
        "Export Standard Tolerance Values" => settings.export_standard_tolerances,
        _ => panic!("unknown checkbox {label:?}"),
    };
    if current != want_checked {
        click_props_button(world, label);
    }
}

pub(super) fn ensure_props_open_for_default_dim(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(PROPS_WIN).is_some() {
        return;
    }
    let name = with_state(|s| s.last_dim_name.clone());
    let target = if !name.is_empty() {
        name
    } else {
        world
            .app()
            .owner
            .sketch_dimension_annotations()
            .expect("annotations")
            .labels
            .first()
            .and_then(|l| l.edit.as_ref().map(|e| e.name.clone()))
            .expect("expected at least one dimension")
    };
    open_props_for(world, &target);
}

pub(super) fn open_value_editor_for(world: &mut ApplicationWorld, param_name: &str) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let pos = annotation_pixel_for(world, param_name);
    left_click(world, pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension to open for {param_name:?}"
    );
}

pub(super) fn ctrl_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.key(key, true);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn exit_to_ready(world: &mut ApplicationWorld) {
    for _ in 0..4 {
        if world.state().sketch_at_ready {
            break;
        }
        world.escape();
        world.pump(Vec::new());
    }
    world.expect_ready();
}
