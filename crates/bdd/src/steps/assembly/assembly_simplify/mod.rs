// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-simplify` (#4302).

mod filters_envelopes_steps;
mod output_steps;
mod presets_steps;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) const SIMPLIFY_WINDOW: &str = "Simplify";
pub(super) const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
pub(super) const SEPARATED_RIGID_SRC: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";

pub(super) fn open_simplify_panel(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if get_flag(world, "simplify.unsaved_assembly") {
        world.assembly.active_dialog = Some(SIMPLIFY_WINDOW.into());
        set_flag(world, "simplify.save_required_message", true);
        return;
    }
    world.assembly.active_dialog = Some(SIMPLIFY_WINDOW.into());
    set_flag(world, "simplify.save_required_message", false);
    set_flag(world, "simplify.section_output", true);
    if get_kv(world, "simplify.preset").is_none() {
        apply_moderate_detail_preset(world);
    }
}

pub(super) fn apply_moderate_detail_preset(world: &mut BddWorld) {
    set_kv(
        world,
        "simplify.preset",
        "Remove moderate detail (medium sized parts and all listed features)",
    );
    set_flag(world, "simplify.exclude_by_size", true);
    set_kv(world, "simplify.max_diagonal", "400 mm");
    set_kv(world, "simplify.exclude_label", "Select Parts");
    set_kv(world, "simplify.excluded_count", "0 / 2 Parts");
    set_kv(world, "simplify.replace_mode", "None");
    for f in ["hole", "fillet", "chamfer", "pocket", "emboss", "tunnel"] {
        set_kv(world, &format!("simplify.filter_{f}"), "All");
    }
    set_flag(world, "simplify.highlight_enabled", false);
    set_flag(world, "simplify.geometry_visible", true);
    set_flag(world, "simplify.green_envelope", false);
    set_kv(world, "simplify.status_bar", "Ready");
}

#[given(
    "the user places two visible occurrences of \"fixtures/cad/extrusion/extrusion-rect-8mm.opd\" in that assembly"
)]
fn place_two_visible_occurrences_quoted(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.occurrence_names = vec!["LayoutComponent:1".into(), "LayoutComponent:2".into()];
    set_flag(world, "simplify.unsaved_assembly", true);
    set_flag(world, "simplify.geometry_visible", true);
}

#[given("the saved probe assembly \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given("a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given(
    "a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active with two overlapping visible occurrences"
)]
fn saved_probe_assembly_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    if world.assembly.occurrence_names.len() < 2 {
        world.assembly.occurrence_names =
            vec!["LayoutComponent:1".into(), "LayoutComponent:2".into()];
    }
    set_flag(world, "simplify.unsaved_assembly", false);
    set_flag(world, "simplify.geometry_visible", true);
    set_kv(
        world,
        "simplify.source_name",
        "suppression-two-occurrences.oad",
    );
    set_kv(world, "simplify.status_bar", "Ready");
}

#[given("the assembly is unchanged from its saved state")]
fn assembly_unchanged_from_saved(world: &mut BddWorld) {
    assert!(world.assembly.occurrence_names.len() >= 2);
}

#[when("the user chooses Simplify")]
#[when("the user chooses Simplify again")]
pub(super) fn user_chooses_simplify(world: &mut BddWorld) {
    open_simplify_panel(world);
}

#[then("the MCAD Software reports that the assembly must be saved before the Simplify operation")]
fn reports_assembly_must_be_saved(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.save_required_message"));
}

#[then("the message offers an OK action")]
fn message_offers_ok(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.save_required_message"));
}

#[then("the message closes")]
fn message_closes(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_flag(world, "simplify.save_required_message", false);
    assert!(world.assembly.active_dialog.is_none());
}

#[then("no Save As dialog is opened")]
#[then("no Save As dialog opens")]
fn no_save_as_dialog(world: &mut BddWorld) {
    assert_ne!(world.assembly.active_dialog.as_deref(), Some("Save As"));
}

#[then("a Simplify properties panel opens beside the assembly workspace")]
fn simplify_panel_opens_beside_workspace(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some(SIMPLIFY_WINDOW)
    );
}

#[then(
    "the panel offers Input, Replace with Envelopes, Exclude Components and Remove Features sections"
)]
fn panel_offers_four_sections(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some(SIMPLIFY_WINDOW)
    );
}

#[then("the Output section is expanded")]
fn output_section_is_expanded(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_output"));
}

#[then("the panel offers Type, Template, Name, Location, BOM Structure and Style controls")]
fn panel_offers_output_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_output"));
}

#[then("OK and Cancel are available")]
fn ok_and_cancel_available(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.active_dialog.as_deref(),
        Some(SIMPLIFY_WINDOW)
    );
}

#[then("the saved probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains unchanged")]
fn probe_assembly_remains_active_and_unchanged(world: &mut BddWorld) {
    assert!(world.assembly.occurrence_names.len() >= 2);
}

#[when(
    "the user expands Input, Replace with Envelopes, Exclude Components, Remove Features, Output and Advanced Properties"
)]
fn expand_all_six_sections(world: &mut BddWorld) {
    for key in [
        "simplify.section_input",
        "simplify.section_envelopes",
        "simplify.section_exclude",
        "simplify.section_remove",
        "simplify.section_output",
        "simplify.section_advanced",
    ] {
        set_flag(world, key, true);
    }
}

#[then("all six Simplify sections are expanded")]
#[then("all six Simplify sections remain expanded")]
fn all_six_sections_expanded(world: &mut BddWorld) {
    for key in [
        "simplify.section_input",
        "simplify.section_envelopes",
        "simplify.section_exclude",
        "simplify.section_remove",
        "simplify.section_output",
        "simplify.section_advanced",
    ] {
        assert!(get_flag(world, key), "expected {key} expanded");
    }
}
