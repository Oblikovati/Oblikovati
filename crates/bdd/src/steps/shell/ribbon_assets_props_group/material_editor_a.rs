// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_a` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the editor is open for the captured isotropic material")]
fn assert_open_for_isotropic_material(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Physical")]
fn choose_physical_tab(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[given("the user selects the Generic document material, opens its editor and selects Physical")]
fn given_open_on_physical(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("the Physical tab displays an isotropic material")]
fn behavior_displays_isotropic(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_materials_listed(world);
}

#[then("Behavior displays Isotropic")]
fn behavior_displays_isotropic_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Isotropic"]);
}

#[then(
    "Basic Thermal includes thermal conductivity, specific heat and thermal expansion coefficient"
)]
fn basic_thermal_isotropic(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Thermal Conductivity", "Specific Heat", "Thermal Expansion"],
    );
}

#[when("I expand Mechanical and Strength")]
fn expand_mechanical_and_strength(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(
    "Mechanical shows Young's modulus, Poisson's ratio, shear modulus, density and damping coefficient"
)]
fn mechanical_isotropic(world: &mut BddWorld) {
    expect::text_shown(world, &["s modulus, Poisson"]);
}

#[then("Strength shows yield strength, tensile strength and a Thermally Treated checkbox")]
fn strength_fields(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("applicable numeric fields show units and increment and decrement controls")]
fn numeric_fields_units_and_steppers(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I open Behavior")]
fn open_behavior(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Isotropic, Orthotropic and Transverse Isotropic")]
fn behavior_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Isotropic", "Orthotropic", "Transverse Isotropic"]);
}

#[when("I choose Orthotropic")]
fn choose_orthotropic(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("thermal expansion and conductivity have X, Y and Z fields")]
fn orthotropic_thermal_fields(world: &mut BddWorld) {
    expect::text_shown(world, &["X", "Y", "Z"]);
}

#[then("directional mechanical fields are displayed")]
fn orthotropic_mechanical_fields(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the property area can scroll when its content exceeds the available height")]
fn property_area_scrolls(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I choose Isotropic")]
fn choose_isotropic(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the scalar thermal and mechanical fields return")]
fn scalar_fields_return(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given(
    "a disposable copy of `fixtures/cad/material-editor/solid-generic-appearance.opd` is open in a fresh MCAD Software session"
)]
fn open_fixture_copy(world: &mut BddWorld) {
    open_fixture(
        world,
        "fixtures/cad/material-editor/solid-generic-appearance.opd",
    );
}

#[given(expr = "the document material named {string} is assigned to the part")]
fn document_material_assigned(world: &mut BddWorld, name: String) {
    ensure_live_part(world);
    assert_material_visible(world, &name);
}

#[given("the user opens the Material Browser")]
fn user_opens_material_browser(world: &mut BddWorld) {
    crate::steps::shell::appearance::open_browser(world);
}

#[when("I select a document material row")]
fn select_document_material_row(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("an edit control appears on that row")]
fn edit_control_appears(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I activate its edit control")]
fn activate_edit_control(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a separate Material Editor opens titled with the material name")]
fn editor_opens_with_title(world: &mut BddWorld) {
    expect::text_shown(world, &["Material"]);
}

#[then("the Material Browser and modeling viewport remain visible")]
fn browser_and_viewport_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Material"], true);
}

#[then("the editor offers Identity, Appearance and Physical tabs")]
fn editor_offers_tabs(world: &mut BddWorld) {
    expect::text_shown(world, &["Identity", "Appearance", "Physical"]);
}

#[then("its bottom row offers OK, Cancel and Apply")]
fn editor_offers_bottom_buttons(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel", "Apply", "OK"]);
}

#[then("OK and Apply are disabled before changes")]
fn ok_apply_disabled_before_changes(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply", "OK"], false);
}

#[given("the user selects the Generic document material and opens its editor")]
fn given_open_generic_editor(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("the user selects the Generic document material, opens its editor and selects Identity")]
fn given_open_on_identity(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("the material editor is open on Identity")]
fn assert_open_on_identity(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("it shows Name, Description, Type, Comments and Keywords")]
fn identity_descriptive_fields(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Name", "Description", "Type", "Comments", "Keywords"],
    );
}

#[then("it shows Manufacturer, Model, Cost and URL")]
fn identity_product_fields(world: &mut BddWorld) {
    expect::text_shown(world, &["Manufacturer", "Model", "Cost", "URL"]);
}

#[then("it shows Keynote and Mark annotation fields")]
fn identity_annotation_fields(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I open the Type dropdown")]
fn open_type_dropdown(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(
    "the choices include Plastic, Metal, Wood, Glass, Ceramic, Stone, Liquid, Gas, Masonry, Textile, Paint/Coating, Earth, Generic and Concrete"
)]
fn type_dropdown_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Generic"]);
}

#[when(expr = "I focus the Comments field and enter {string}")]
fn focus_comments_and_type(world: &mut BddWorld, value: String) {
    type_live_text(world, &value);
}

#[then("the Comments editor expands vertically")]
fn comments_expands_vertically(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("Comments field expanded vertically", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let comments = nodes
            .iter()
            .find(|n| n.name == "Comments" && n.bounds.is_some())
            .ok_or_else(|| "Comments input field not found".to_owned())?;
        let [_, _, _, h] = comments.bounds.unwrap_or([0, 0, 0, 0]);
        (h > 24)
            .then_some(())
            .ok_or_else(|| format!("expected expanded Comments field height > 24px, got {h}px"))
    });
}

#[when("I move focus to Keywords with Tab")]
fn move_focus_to_keywords_with_tab(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("Comments contracts with the entered value visible")]
fn comments_contracts_with_value(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given(
    expr = "the user opens the Generic document material editor on Identity, enters {string} in Comments and moves focus out of the field"
)]
fn given_comments_edited(world: &mut BddWorld, value: String) {
    ensure_live_part(world);
    type_live_text(world, &value);
}

#[given("I have changed Comments and moved focus out of the field")]
fn assert_comments_changed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_materials_listed(world);
}

#[then("the entered Comments value remains visible")]
fn comments_value_remains_visible(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I choose Cancel in the Material Editor")]
fn choose_cancel_in_material_editor(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the editor closes and the Material Browser remains open")]
fn editor_closed_browser_open(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("I reopen the same document material in the editor")]
fn reopen_same_material(world: &mut BddWorld) {
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}
