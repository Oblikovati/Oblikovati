// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-component-mirror`.
mod setup;

use super::*;
use cucumber::{given, then, when};
use setup::{
    DIALOG_TITLE, checkbox_is_checked, clear_file_name_rule_and_blur, click_browser_occurrence,
    click_dialog_control, click_dialog_occurrence, click_point, dialog_has, dialog_status_markers,
    dialog_texts, open_mirror_components, open_staged_assembly, select_layout2_and_yz,
    stage_assembly_fixture,
};

pub(super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if diagnostics::window_geometry(DIALOG_TITLE).is_none() {
        return false;
    }
    click_dialog_control(world, label);
    true
}

#[given(
    "a disposable writable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `fixtures/cad/extrusion/extrusion-rect-8mm.opd` component"
)]
fn stage_disposable_assembly(world: &mut ApplicationWorld) {
    stage_assembly_fixture(world);
}

#[given(
    "the staged assembly is active in a fresh MCAD Software session with isolated default preferences"
)]
fn open_staged_assembly_session(world: &mut ApplicationWorld) {
    open_staged_assembly(world);
}

#[given(
    "LayoutComponent:1 and LayoutComponent:2 are visible occurrences of the same file-backed solid"
)]
fn verify_two_visible_occurrences(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 2, "expected 2 root occurrences");
    assert_eq!(browser.occurrences[0].name, "LayoutComponent:1");
    assert_eq!(browser.occurrences[1].name, "LayoutComponent:2");
    assert_eq!(
        browser.occurrences[0].component,
        browser.occurrences[1].component
    );
}

#[given("any new source-path output files are written within the staged directory")]
fn verify_staged_directory(world: &mut ApplicationWorld) {
    assert!(world.scratch.is_some(), "expected staged temp directory");
}

#[given("no component is selected")]
fn verify_no_component_selected(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.selected_occurrence.is_none());
}

#[when("the user chooses Mirror on the Assemble ribbon")]
#[when("the user opens Mirror on the Assemble ribbon")]
fn choose_mirror_on_assemble_ribbon(world: &mut ApplicationWorld) {
    open_mirror_components(world);
}

#[then("Mirror Components opens on the Status stage with an empty selection hierarchy")]
fn opens_on_status_stage_empty(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(DIALOG_TITLE).is_some());
    let texts = dialog_texts(world);
    assert!(texts.iter().any(|t| t == "Status"), "got {texts:?}");
    assert!(
        dialog_status_markers(world).is_empty(),
        "expected empty selection hierarchy"
    );
}

#[then("Next is disabled")]
fn next_is_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Next"), "expected Next disabled");
}

#[then("Next is enabled")]
#[then("Next is enabled again")]
#[then("Next remains enabled")]
fn next_is_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Next"), "expected Next enabled");
}

#[then("Mirror Relationships is checked and Ground New Components is unchecked")]
fn default_status_checkboxes(world: &mut ApplicationWorld) {
    assert!(checkbox_is_checked(world, "Mirror Relationships"));
    assert!(!checkbox_is_checked(world, "Ground New Components"));
}

#[when("the user selects LayoutComponent:2 in the browser")]
fn select_layout2_in_browser(world: &mut ApplicationWorld) {
    click_browser_occurrence(world, "LayoutComponent:2");
}

#[then("the occurrence appears beneath the assembly in the dialog hierarchy")]
fn occurrence_in_dialog_hierarchy(world: &mut ApplicationWorld) {
    if let Some(copy) = world.state().copy_components {
        assert_eq!(copy.rows.len(), 1);
        assert_eq!(copy.rows[0].occurrence_name, "Component:1");
        return;
    }
    let texts = dialog_texts(world);
    assert!(
        texts.iter().any(|t| t == "LayoutComponent:2"),
        "expected LayoutComponent:2 in dialog hierarchy: {texts:?}"
    );
}

#[when("the user chooses the YZ Plane shortcut button")]
#[when("the user selects the YZ origin mirror plane")]
fn choose_yz_plane_shortcut(world: &mut ApplicationWorld) {
    click_dialog_control(world, "YZ Plane");
}

#[then("the origin plane is highlighted in the browser and viewport")]
fn origin_plane_highlighted(world: &mut ApplicationWorld) {
    let yz = setup::find_run_in_window(world, "Model", "YZ Plane").clone();
    let xz = setup::find_run_in_window(world, "Model", "XZ Plane").clone();
    let yz_bg = world.pixel_at([yz.maximum[0] as usize + 6, yz.center()[1] as usize]);
    let xz_bg = world.pixel_at([xz.maximum[0] as usize + 6, xz.center()[1] as usize]);
    assert_ne!(
        yz_bg, xz_bg,
        "expected YZ Plane row highlighted differently from unselected XZ Plane in Model browser"
    );
    let projected = world
        .app()
        .window
        .sketch_pixels(
            oblikovati_model::sketch::SketchPlane::yz(),
            &[[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
        )
        .expect("expected YZ origin plane projection in viewport");
    assert_eq!(projected.len(), 4);
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in the browser and chooses the YZ origin plane"
)]
#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in green mirror status and chooses the YZ origin plane"
)]
fn given_open_select_layout2_yz(world: &mut ApplicationWorld) {
    select_layout2_and_yz(world);
}

#[given("Mirror Components has a selected component and YZ origin mirror plane")]
#[given("Mirror Components has one selected component and a selected mirror plane")]
#[given(
    "Mirror Components has a file-backed occurrence in green mirror status and the YZ origin plane selected"
)]
fn verify_selected_component_and_yz(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(texts.iter().any(|t| t == "LayoutComponent:2"));
    assert!(world.run_is_enabled("Next"));
}

#[then("the File Names stage lists source names, output names, location, and status")]
fn file_names_stage_columns(world: &mut ApplicationWorld) {
    for col in ["Source Name", "Output Name", "Location", "Status"] {
        assert!(
            dialog_has(world, col),
            "missing {col} in {:?}",
            dialog_texts(world)
        );
    }
}

#[then("the component output name has a _MIR suffix and status New File")]
#[then("the File Names table proposes a new component name ending in _MIR")]
fn component_output_has_mir_suffix(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(
        texts
            .iter()
            .any(|t| t.contains("_MIR") && t.ends_with(".opd")),
        "expected _MIR.opd output name in {texts:?}"
    );
    assert!(dialog_has(world, "New File"), "got {texts:?}");
}

#[then("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut ApplicationWorld) {
    if let Some(copy) = world.state().copy_components {
        assert!(!copy.create_new_assembly);
    } else {
        assert!(!checkbox_is_checked(world, "Create New Assembly"));
    }
}

#[when("the user checks Create New Assembly")]
fn check_create_new_assembly(world: &mut ApplicationWorld) {
    if world.state().copy_components.is_some() {
        super::assembly_component_copy::setup::click_copy_control(world, "CreateNewAssembly");
    } else {
        click_dialog_control(world, "Create New Assembly");
    }
}

#[then("the assembly output row has a _MIR suffix and status New File")]
fn assembly_output_has_mir_suffix(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(
        texts
            .iter()
            .any(|t| t.contains("_MIR") && t.ends_with(".oad")),
        "expected _MIR.oad output name in {texts:?}"
    );
    assert!(dialog_has(world, "New File"), "got {texts:?}");
}

#[when("the user chooses Return to Selection")]
fn choose_return_to_selection(world: &mut ApplicationWorld) {
    if world.state().copy_components.is_some() {
        super::assembly_component_copy::setup::click_copy_control(world, "ReturntoSelection");
    } else {
        click_dialog_control(world, "Return to Selection");
    }
}

#[then("the Status stage shows the selected component and mirror plane")]
fn status_stage_shows_selection(world: &mut ApplicationWorld) {
    assert!(dialog_has(world, "Status"), "got {:?}", dialog_texts(world));
    assert!(dialog_has(world, "LayoutComponent:2"));
    assert!(dialog_has(world, "YZ Plane"));
}

#[given("the user opens Mirror Components from the Assemble ribbon")]
fn given_open_mirror_components(world: &mut ApplicationWorld) {
    open_mirror_components(world);
}

#[given("Mirror Components is open on the Status stage")]
fn verify_open_on_status_stage(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(texts.iter().any(|t| t == "Status"), "got {texts:?}");
}

#[when("the user expands its additional options")]
fn expand_additional_options(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Options >>");
}

#[then("Reuse Standard Content and Factory Parts is checked")]
fn reuse_standard_content_checked(world: &mut ApplicationWorld) {
    if let Some(copy) = world.state().copy_components {
        assert!(copy.additional_options_expanded && copy.reuse_standard_content);
    } else {
        assert!(checkbox_is_checked(
            world,
            "Reuse Standard Content and Factory Parts"
        ));
    }
}

#[then("the Mirrored, Reused, and Standard Content preview options are checked")]
fn preview_options_checked(world: &mut ApplicationWorld) {
    assert!(checkbox_is_checked(world, "Mirrored"));
    assert!(checkbox_is_checked(world, "Reused"));
    assert!(checkbox_is_checked(world, "Standard Content"));
}

#[then("the dialog closes and the assembly returns to Ready")]
fn dialog_closes_and_ready(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(DIALOG_TITLE).is_none(),
        "expected {DIALOG_TITLE} to close"
    );
    world.expect_text("Ready");
}

#[when("the user selects the component row in the status hierarchy")]
fn select_component_row(world: &mut ApplicationWorld) {
    click_dialog_occurrence(world, "LayoutComponent:2", 0);
}

#[when("chooses the yellow reuse status control")]
fn choose_yellow_reuse(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Reuse");
}

#[then("the component status marker changes from green to yellow")]
fn marker_changed_to_yellow(world: &mut ApplicationWorld) {
    assert_eq!(dialog_status_markers(world), vec!["[R]"]);
}

#[then("the File Names table lists the assembly row without a new component file row")]
fn file_names_omits_reused_component(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(texts.iter().any(|t| t.ends_with(".oad")), "got {texts:?}");
    assert!(
        !texts.iter().any(|t| t.ends_with("_MIR.opd")),
        "expected no new component file row, got {texts:?}"
    );
}

#[then("a newly numbered occurrence of the same component appears at the assembly browser root")]
fn newly_numbered_reused_occurrence(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 3, "expected 3 root occurrences");
    assert_eq!(browser.occurrences[2].name, "LayoutComponent:3");
    assert!(
        browser.occurrences[2]
            .component
            .ends_with(&browser.occurrences[1].component),
        "expected same component reference: {:?} vs {:?}",
        browser.occurrences[2].component,
        browser.occurrences[1].component
    );
}

#[given("the component has the green mirror status and Next is enabled")]
fn green_status_and_next_enabled(world: &mut ApplicationWorld) {
    assert_eq!(dialog_status_markers(world), vec!["[M]"]);
    assert!(world.run_is_enabled("Next"));
}

#[when("chooses the red-cross status control")]
fn choose_red_cross_status(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Exclude");
}

#[then("the component has a red-cross status marker")]
fn component_has_red_cross(world: &mut ApplicationWorld) {
    assert_eq!(dialog_status_markers(world), vec!["[X]"]);
}

#[when("the user chooses the green mirror status control")]
fn choose_green_mirror_status(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Mirror");
}

#[then("the component has a green status marker")]
fn component_has_green_marker(world: &mut ApplicationWorld) {
    assert_eq!(dialog_status_markers(world), vec!["[M]"]);
}

#[given(
    "a disposable native assembly contains two root occurrences of the same file-backed component"
)]
fn verify_disposable_two_root_occurrences(world: &mut ApplicationWorld) {
    verify_two_visible_occurrences(world);
}

#[when("selects LayoutComponent:1 and LayoutComponent:2 in succession in the browser")]
fn select_both_occurrences_in_browser(world: &mut ApplicationWorld) {
    click_browser_occurrence(world, "LayoutComponent:1");
    click_browser_occurrence(world, "LayoutComponent:2");
}

#[then("both occurrences appear as separate rows in the status hierarchy")]
fn both_occurrences_in_hierarchy(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(texts.iter().any(|t| t == "LayoutComponent:1"));
    assert!(texts.iter().any(|t| t == "LayoutComponent:2"));
    assert_eq!(dialog_status_markers(world).len(), 2);
}

#[when("selects the first occurrence row and chooses the red-cross status control")]
fn exclude_first_occurrence_row(world: &mut ApplicationWorld) {
    click_dialog_occurrence(world, "LayoutComponent:1", 0);
    click_dialog_control(world, "Exclude");
}

#[then("the first row has a red-cross marker and the second retains a green marker")]
fn first_red_second_green(world: &mut ApplicationWorld) {
    assert_eq!(dialog_status_markers(world), vec!["[X]", "[M]"]);
}

#[then("the File Names table lists the second occurrence and omits the first")]
fn file_names_lists_second_omits_first(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(
        texts.iter().any(|t| t.contains("LayoutComponent:2")),
        "expected LayoutComponent:2 in {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t.contains("LayoutComponent:1")),
        "expected LayoutComponent:1 omitted in {texts:?}"
    );
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2, chooses the YZ origin plane and chooses Next"
)]
fn given_open_to_file_names(world: &mut ApplicationWorld) {
    select_layout2_and_yz(world);
    click_dialog_control(world, "Next");
}

#[given("the File Names stage proposes a new file for a mirrored component")]
fn verify_file_names_proposes_new_file(world: &mut ApplicationWorld) {
    component_output_has_mir_suffix(world);
}

#[given("the File Name rule is the source file name followed by _MIR")]
#[then("the source file name followed by _MIR is restored as the rule")]
fn verify_default_file_name_rule(world: &mut ApplicationWorld) {
    assert!(
        dialog_has(world, "<Source File Name>_MIR"),
        "expected <Source File Name>_MIR in {:?}",
        dialog_texts(world)
    );
}

#[when("the user clears the File Name rule and moves focus away")]
fn clear_rule_and_blur(world: &mut ApplicationWorld) {
    clear_file_name_rule_and_blur(world);
}

#[then("a warning indicator appears beside the empty rule")]
fn warning_indicator_appears(world: &mut ApplicationWorld) {
    let texts = dialog_texts(world);
    assert!(
        texts.iter().any(|t| t == "!"),
        "expected warning indicator '!' in {texts:?}"
    );
}

#[when("the user opens the File Name token menu")]
fn open_token_menu(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Tokens");
}

#[then(
    "the menu offers assembly name, date parts, project name, source file name, unique number, and Reset"
)]
fn token_menu_offers_all_items(world: &mut ApplicationWorld) {
    for item in [
        "Assembly Name",
        "Year",
        "Month",
        "Day",
        "Project Name",
        "Source File Name",
        "Unique Number",
        "Reset",
    ] {
        world.expect_text(item);
    }
}

#[when("the user chooses Reset")]
fn choose_token_reset(world: &mut ApplicationWorld) {
    let reset = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "Reset")
        .expect("expected Reset in token menu");
    click_point(world, diagnostics::pointer_pixels(reset.center()));
}

#[then("a new root occurrence with the proposed suffixed name appears in the assembly browser")]
fn new_mirrored_root_occurrence_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 3, "expected 3 root occurrences");
    assert!(
        browser.occurrences[2]
            .name
            .contains("extrusion-rect-8mm_MIR"),
        "expected suffixed occurrence name, got {:?}",
        browser.occurrences[2].name
    );
    let scratch = world.scratch.as_ref().expect("expected staged dir");
    assert!(
        scratch
            .path()
            .join("extrusion/extrusion-rect-8mm_MIR.opd")
            .exists(),
        "expected mirrored .opd written inside staged directory"
    );
}
