// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-placement` (#4302).

use super::{
    assembly_constraint_dialog::type_into_widget, occurrence_selection::empty_viewport_point,
};
use crate::{
    steps::{
        assembly::helpers::{
            capture_assembly_frame, click_widget_live, ensure_assembly_document, find_occ,
            list_occurrences, record_wire, refresh_assembly_state, wait_for_field, wait_for_widget,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CreateDocumentArgs;

const LAYOUT_COMPONENT_FIXTURE: &str =
    "fixtures/cad/component-placement-native/LayoutComponent.opd";

fn viewport_center(world: &BddWorld) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .shell
        .os_window
        .as_ref()
        .expect("expected live OS window bounds")
        .bounds;
    let left = wx.saturating_add((ww / 4).max(260));
    let top = wy.saturating_add(180);
    let right = wx.saturating_add(ww);
    let bottom = wy.saturating_add(wh.saturating_sub(36));
    [
        left.saturating_add(right.saturating_sub(left) / 2),
        top.saturating_add(bottom.saturating_sub(top) / 2),
    ]
}

fn staged_layout_component(world: &mut BddWorld) -> std::path::PathBuf {
    world
        .copy_pinned_fixture(LAYOUT_COMPONENT_FIXTURE)
        .expect("stage LayoutComponent.opd fixture")
}

/// Creates an empty "Assembly1" over the wire and tracks it as the active document;
/// `failure` is the panic message when `documents.create` fails.
pub(super) fn create_active_wire_assembly(world: &mut BddWorld, failure: &str) {
    record_wire(world, "documents.create");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "Assembly1".into(),
            sub_type: String::new(),
        })
        .expect(failure);
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    world.shell.open_documents.push((info.name, info.id));
    refresh_assembly_state(world);
}

#[given("an unsaved empty metric assembly is active in the MCAD Software")]
fn unsaved_empty_metric_assembly_active(world: &mut BddWorld) {
    world
        .launch_app(&[])
        .expect("launch live oblikovati window");
    create_active_wire_assembly(world, "documents.create empty assembly should succeed");
    assert!(
        list_occurrences(world).is_empty(),
        "expected empty assembly to start with 0 occurrences"
    );
    world.assembly.selected_occurrence = None;
}

#[given(
    "the component fixture \"fixtures/cad/component-placement-native/LayoutComponent.opd\" is available"
)]
fn layout_component_fixture_available(world: &mut BddWorld) {
    let path = world
        .pinned_fixture(LAYOUT_COMPONENT_FIXTURE)
        .expect("expected LayoutComponent.opd fixture");
    assert!(path.is_file(), "expected published fixture at {path:?}");
}

#[when("the user chooses Place on the Assemble ribbon")]
fn choose_place_on_assemble_ribbon(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Place");
}

#[then("the \"Place Component\" file chooser opens")]
fn place_component_file_chooser_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Place Component"], true);
}

#[when("the user navigates to the \"component-placement-native\" fixture folder")]
fn navigate_to_component_placement_folder(world: &mut BddWorld) {
    let staged = staged_layout_component(world);
    let folder = staged.parent().expect("the folder of the staged fixture");
    type_into_widget(world, "Look in", &folder.to_string_lossy());
    world.tap_key("Return").expect("go to the fixture folder");
    let _ = wait_for_widget(world, "LayoutComponent.opd");
}

#[when("selects \"LayoutComponent.opd\"")]
fn select_layout_component_file(world: &mut BddWorld) {
    click_widget_live(world, "LayoutComponent.opd");
    wait_for_field(world, "File name", "LayoutComponent.opd");
}

#[when("selects \"LayoutComponent.opd\" in the \"Place Component\" file chooser")]
fn select_layout_component_in_place_chooser(world: &mut BddWorld) {
    place_component_file_chooser_opens(world);
    navigate_to_component_placement_folder(world);
    select_layout_component_file(world);
}

#[then("the component preview is shown in the file chooser")]
fn component_preview_shown_in_file_chooser(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Component preview");
    capture_assembly_frame(world, "assembly-placement-file-preview");
}

#[then("Model State is \"[Primary]\"")]
fn model_state_is_primary(world: &mut BddWorld) {
    expect::text_shown(world, &["Model State: [Primary]"]);
}

#[then("Design View is \"Last Active\"")]
fn design_view_is_last_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Design View: Last Active"]);
}

#[then("Associative is unchecked")]
fn associative_is_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative"], false);
}

#[when("chooses Open")]
fn chooses_open_in_place_dialog(world: &mut BddWorld) {
    click_widget_live(world, "Open");
    expect::panel_open(world, &["Place Component"], false);
}

#[then("a placement preview appears in the assembly viewport")]
fn placement_preview_appears_in_viewport(world: &mut BddWorld) {
    let center = viewport_center(world);
    world.hover_at(center).expect("move over the viewport");
    expect::status(world, &["Click to place LayoutComponent"]);
    assert!(
        list_occurrences(world).is_empty(),
        "the preview must not change the assembly"
    );
    capture_assembly_frame(world, "assembly-placement-preview");
}

#[then("the Place Component command remains active")]
fn place_component_command_remains_active(world: &mut BddWorld) {
    expect::status(world, &["Click to place LayoutComponent"]);
}

#[when("the user clicks once in the viewport")]
#[when("clicks once in the assembly viewport")]
fn click_once_in_assembly_viewport(world: &mut BddWorld) {
    let center = viewport_center(world);
    world
        .click_at(center)
        .expect("click once in assembly viewport");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < deadline {
        refresh_assembly_state(world);
        if !world.assembly.occurrence_names.is_empty() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    refresh_assembly_state(world);
}

#[then("one occurrence named \"LayoutComponent:1\" is listed in the assembly browser")]
fn one_occurrence_named_layout_component_1(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let names: Vec<_> = occs.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["LayoutComponent:1"]);
    expect::browser_rows(world, &["LayoutComponent:1"], true);
}

#[then("the component geometry is visible in the viewport")]
fn component_geometry_visible_in_viewport(world: &mut BddWorld) {
    assert!(find_occ(world, "LayoutComponent:1").visible);
    capture_assembly_frame(world, "assembly-placement-visible");
}

#[then("the Place Component command remains active for another placement")]
fn place_component_remains_active_for_repeat(world: &mut BddWorld) {
    expect::status(world, &["Click to place LayoutComponent"]);
}

#[when("the user right-clicks in the viewport during repeat placement")]
fn right_click_during_repeat_placement(world: &mut BddWorld) {
    let center = viewport_center(world);
    world
        .right_click_at(center)
        .expect("right-click viewport during repeat placement");
}

#[then("the viewport context menu lists Home View, Previous View, and How To")]
fn placement_context_menu_lists_items(world: &mut BddWorld) {
    expect::text_shown(world, &["Home View", "Previous View", "How To"]);
    expect::text_absent(world, &["Help Topics"]);
}

#[then(
    "the in-canvas placement controls show Cancel, OK, 90-degree rotation controls for X, Y, and Z, Use iMates, and Place Grounded at Origin"
)]
fn in_canvas_placement_controls_shown(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Cancel",
            "OK",
            "Rotate X 90",
            "Rotate Y 90",
            "Rotate Z 90",
            "Use iMates",
            "Place Grounded at Origin",
        ],
    );
}

#[when("the user clicks Cancel in the in-canvas placement controls")]
fn click_cancel_in_placement_controls(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
}

#[then("the pending repeat placement ends")]
fn pending_repeat_placement_ends(world: &mut BddWorld) {
    expect::text_absent(world, &["Place Grounded at Origin"]);
}

#[then("\"LayoutComponent:1\" remains listed and visible")]
#[then("the occurrence remains listed and visible")]
fn layout_component_1_remains_listed_and_visible(world: &mut BddWorld) {
    assert!(find_occ(world, "LayoutComponent:1").visible);
    assert_eq!(list_occurrences(world).len(), 1, "expected one component");
    expect::browser_rows(world, &["LayoutComponent:1"], true);
    capture_assembly_frame(world, "assembly-placement-remains");
}

#[then("the command status returns to Ready")]
fn command_status_returns_to_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("the user clicks empty viewport space outside the occurrence")]
fn click_empty_viewport_space(world: &mut BddWorld) {
    let beside = empty_viewport_point(world);
    world.click_at(beside).expect("click empty viewport space");
}

#[then("its appearance returns to neutral shading")]
fn occurrence_returns_to_neutral_shading(world: &mut BddWorld) {
    // The outline of a component comes only from the selection.
    expect::widget_checked(world, &["LayoutComponent:1"], false);
    expect::status(world, &["Ready"]);
    capture_assembly_frame(world, "assembly-placement-neutral");
}

#[when("the user right-clicks in the viewport")]
fn right_click_in_viewport_neutral(world: &mut BddWorld) {
    let beside = empty_viewport_point(world);
    world
        .right_click_at(beside)
        .expect("right-click viewport outside placement preview");
}

#[then("the viewport context menu opens")]
fn viewport_context_menu_opens(world: &mut BddWorld) {
    expect::text_shown(world, &["Home View"]);
}

#[then("the context menu includes Home View, Previous View, and Help Topics")]
fn context_menu_includes_home_previous_help(world: &mut BddWorld) {
    expect::text_shown(world, &["Home View", "Previous View", "Help Topics"]);
}

#[then(
    "the marking menu offers Place Component, Measure, Constraint, Undo, Pattern Component, Free Rotate, Free Move, and Create Component"
)]
fn marking_menu_offers_assembly_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Place Component",
            "Measure",
            "Constraint",
            "Undo",
            "Pattern Component",
            "Free Rotate",
            "Free Move",
            "Create Component",
        ],
    );
}
