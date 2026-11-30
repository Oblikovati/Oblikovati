// SPDX-License-Identifier: GPL-2.0-only
//! UI interaction helpers and scenario state for `assembly/assembly-in-place-component`.
use super::super::*;
use oblikovati_gui::GuiAssemblyInPlaceAction;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};
use std::cell::RefCell;
use std::path::PathBuf;

pub(super) const CREATE_DIALOG: &str = "Create In-Place Component";
pub(super) const OPEN_TEMPLATE_WINDOW: &str = "Open Template";
pub(super) const SAVE_AS_WINDOW: &str = "Save As";
pub(super) const OCC_PROPS_WINDOW: &str = "Occurrence Properties";
pub(super) const BOM_WINDOW: &str = "Bill of Materials";
pub(super) const PLANE_CONSTRAINT_LABEL: &str = "Constrain sketch plane to selected face or plane";

#[derive(Default)]
pub(super) struct ScenarioScratch {
    pub(super) writable_dir: Option<PathBuf>,
    pub(super) saved_part_name: Option<String>,
    pub(super) saved_virtual_name: Option<String>,
    pub(super) saved_assembly_name: Option<String>,
    pub(super) last_created_name: Option<String>,
    pub(super) last_occurrence_count: usize,
    pub(super) unique_counter: u32,
}

thread_local! {
    pub(super) static SCRATCH: RefCell<ScenarioScratch> = RefCell::new(ScenarioScratch::default());
}

pub(super) fn is_in_place_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with(
            "features/assembly/assembly-in-place-component/assembly-in-place-component.feature",
        )
    })
}

pub(super) fn norm(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

pub(super) fn window_shows(world: &ApplicationWorld, window: &str, expected: &str) -> bool {
    norm(&world.window_text(window)).contains(&norm(expected))
}

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    settle(world);
}

pub(super) fn double_click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    world.click(position);
    settle(world);
}

pub(super) fn right_click_at(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.right_click(position);
    settle(world);
}

pub(super) fn find_in_window<'a>(
    world: &'a ApplicationWorld,
    window: &str,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let (origin, size) = diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected open window {window:?}; saw {}", world.text()));
    let wanted = norm(label);
    let inside = |run: &&diagnostics::RenderedRun| {
        let [x, y] = run.center();
        x >= origin[0] && x <= origin[0] + size[0] && y >= origin[1] && y <= origin[1] + size[1]
    };
    world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| inside(run) && norm(&run.text) == wanted)
        .or_else(|| {
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| inside(run) && norm(&run.text).contains(&wanted))
        })
        .unwrap_or_else(|| {
            panic!(
                "expected {label:?} in window {window:?}; saw {:?}",
                world.window_text(window)
            )
        })
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let pos = pointer_pixels(find_in_window(world, window, label).center());
    click_at(world, pos);
}

pub(super) fn click_input_below_label(world: &mut ApplicationWorld, window: &str, label: &str) {
    let run = find_in_window(world, window, label);
    let pos = pointer_pixels([run.minimum[0] + 40., run.maximum[1] + 14.]);
    click_at(world, pos);
}

pub(super) fn replace_input_below_label(
    world: &mut ApplicationWorld,
    window: &str,
    label: &str,
    value: &str,
) {
    click_input_below_label(world, window, label);
    world.key(ViewportPhysicalKey::A, true);
    world.key(ViewportPhysicalKey::Backspace, false);
    if !value.is_empty() {
        world.type_text(value);
    }
    settle(world);
}

pub(super) fn click_browse_button_for(world: &mut ApplicationWorld, label: &str) {
    let (origin, size) = diagnostics::window_geometry(CREATE_DIALOG)
        .unwrap_or_else(|| panic!("expected {CREATE_DIALOG} open"));
    let anchor = find_in_window(world, CREATE_DIALOG, label);
    let target_y = anchor.maximum[1] + 14.;
    let ellipsis = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            let [x, y] = r.center();
            x >= origin[0]
                && x <= origin[0] + size[0]
                && y >= origin[1]
                && y <= origin[1] + size[1]
                && norm(&r.text) == "..."
        })
        .min_by(|a, b| {
            (a.center()[1] - target_y)
                .abs()
                .total_cmp(&(b.center()[1] - target_y).abs())
        })
        .unwrap_or_else(|| panic!("expected '...' browse button near {label:?}"));
    let pos = pointer_pixels(ellipsis.center());
    click_at(world, pos);
}

pub(super) fn select_combo_below_label(world: &mut ApplicationWorld, label: &str, option: &str) {
    click_input_below_label(world, CREATE_DIALOG, label);
    let wanted = norm(option);
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| norm(&r.text) == wanted || norm(&r.text).contains(&wanted))
        .unwrap_or_else(|| {
            panic!(
                "expected combo option {option:?} under {label:?}; saw {}",
                world.text()
            )
        });
    let pos = pointer_pixels(run.center());
    click_at(world, pos);
}

pub(super) fn set_dialog_checkbox(world: &mut ApplicationWorld, label: &str, want: bool) {
    let is_checked = world.checked(label);
    if is_checked != want {
        click_in_window(world, CREATE_DIALOG, label);
    }
    assert_eq!(
        world.checked(label),
        want,
        "expected checkbox {label:?} to be {want}"
    );
}

pub(super) fn open_create_dialog(world: &mut ApplicationWorld) {
    let pos = rendered_label_center("Create");
    click_at(world, pos);
    assert!(
        diagnostics::window_geometry(CREATE_DIALOG).is_some(),
        "expected {CREATE_DIALOG} to open; saw {}",
        world.text()
    );
}

pub(super) fn writable_dir() -> String {
    SCRATCH.with(|s| {
        s.borrow()
            .writable_dir
            .as_ref()
            .expect("expected writable directory from Background")
            .to_string_lossy()
            .into_owned()
    })
}

pub(super) fn set_location_to_writable(world: &mut ApplicationWorld) {
    let dir = writable_dir();
    replace_input_below_label(world, CREATE_DIALOG, "New File Location", &dir);
}

pub(super) fn select_template(world: &mut ApplicationWorld, template_fragment: &str) {
    select_combo_below_label(world, "Template", template_fragment);
}

pub(super) fn next_unique_name(prefix: &str) -> String {
    SCRATCH.with(|s| {
        let mut guard = s.borrow_mut();
        guard.unique_counter += 1;
        format!("{prefix}_{}", guard.unique_counter)
    })
}

pub(super) fn create_virtual_component_via_ui(
    world: &mut ApplicationWorld,
    name: &str,
    bom: Option<&str>,
) {
    open_create_dialog(world);
    set_dialog_checkbox(world, "Virtual Component", true);
    if let Some(structure) = bom {
        select_combo_below_label(world, "Default BOM Structure", structure);
    }
    replace_input_below_label(world, CREATE_DIALOG, "New Component Name", name);
    click_in_window(world, CREATE_DIALOG, "OK");
    settle(world);
}

pub(super) fn pick_assembly_xy_plane(world: &mut ApplicationWorld) {
    let (origin, size) = diagnostics::window_geometry("Model")
        .unwrap_or_else(|| panic!("expected Model browser open"));
    let run = world
        .frame
        .runs
        .iter()
        .find(|r| {
            let [x, y] = r.center();
            x >= origin[0]
                && x <= origin[0] + size[0]
                && y >= origin[1]
                && y <= origin[1] + size[1]
                && norm(&r.text) == "XYPlane"
        })
        .unwrap_or_else(|| panic!("expected XY Plane in Model browser; saw {}", world.text()));
    let pos = pointer_pixels(run.center());
    click_at(world, pos);
}

pub(super) fn choose_return(world: &mut ApplicationWorld) {
    let pos = rendered_label_center("Return");
    click_at(world, pos);
}

pub(super) fn occurrence_count(world: &mut ApplicationWorld) -> usize {
    world
        .state()
        .browser
        .as_ref()
        .map(|b| b.occurrences.len())
        .unwrap_or(0)
}

pub(super) fn dispatch_in_place(world: &mut ApplicationWorld, action: GuiAssemblyInPlaceAction) {
    let _ = world
        .app()
        .owner
        .assembly_in_place_command(action)
        .expect("in-place action should succeed");
    settle(world);
}

pub(super) fn find_browser_occurrence_run<'a>(
    world: &'a ApplicationWorld,
    name: &str,
) -> &'a diagnostics::RenderedRun {
    find_in_window(world, "Model", name)
}

pub(super) fn right_click_occurrence(world: &mut ApplicationWorld, name: &str) {
    let pos = pointer_pixels(find_browser_occurrence_run(world, name).center());
    right_click_at(world, pos);
}

pub(super) fn hover_in_popup(world: &mut ApplicationWorld, label: &str) {
    let wanted = norm(label);
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| norm(&r.text) == wanted || norm(&r.text).contains(&wanted))
        .unwrap_or_else(|| panic!("expected popup item {label:?}; saw {}", world.text()));
    let pos = pointer_pixels(run.center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pos,
        modifiers: Default::default(),
    })]);
    settle(world);
}

pub(super) fn current_name_field_text(world: &ApplicationWorld) -> String {
    let (origin, _size) = diagnostics::window_geometry(CREATE_DIALOG)
        .unwrap_or_else(|| panic!("expected {CREATE_DIALOG} open"));
    let anchor = find_in_window(world, CREATE_DIALOG, "New Component Name");
    let min_y = anchor.maximum[1] + 2.;
    let max_y = anchor.maximum[1] + 32.;
    let max_x = origin[0] + 295.;
    world
        .frame
        .runs
        .iter()
        .find(|r| {
            let [x, y] = r.center();
            x >= origin[0]
                && x <= max_x
                && y >= min_y
                && y <= max_y
                && r.text != "New Component Name"
        })
        .map(|r| r.text.clone())
        .unwrap_or_default()
}
