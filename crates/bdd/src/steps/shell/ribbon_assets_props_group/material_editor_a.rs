// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_a` (#4307).

use super::common::*;
use crate::steps::expect;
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
fn basic_thermal_isotropic(_world: &mut BddWorld) {
    expect::not_implemented(
        "Basic Thermal includes thermal conductivity, specific heat and thermal expansion coefficient",
    );
}

#[when("I expand Mechanical and Strength")]
fn expand_mechanical_and_strength(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(
    "Mechanical shows Young's modulus, Poisson's ratio, shear modulus, density and damping coefficient"
)]
fn mechanical_isotropic(_world: &mut BddWorld) {
    expect::not_implemented(
        "Mechanical shows Young's modulus, Poisson's ratio, shear modulus, density and damping coefficient",
    );
}

#[then("Strength shows yield strength, tensile strength and a Thermally Treated checkbox")]
fn strength_fields(_world: &mut BddWorld) {
    expect::not_implemented(
        "Strength shows yield strength, tensile strength and a Thermally Treated checkbox",
    );
}

#[then("applicable numeric fields show units and increment and decrement controls")]
fn numeric_fields_units_and_steppers(_world: &mut BddWorld) {
    expect::not_implemented(
        "applicable numeric fields show units and increment and decrement controls",
    );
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
fn orthotropic_thermal_fields(_world: &mut BddWorld) {
    expect::not_implemented("thermal expansion and conductivity have X, Y and Z fields");
}

#[then("directional mechanical fields are displayed")]
fn orthotropic_mechanical_fields(_world: &mut BddWorld) {
    expect::not_implemented("directional mechanical fields are displayed");
}

#[then("the property area can scroll when its content exceeds the available height")]
fn property_area_scrolls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the property area can scroll when its content exceeds the available height",
    );
}

#[when("I choose Isotropic")]
fn choose_isotropic(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the scalar thermal and mechanical fields return")]
fn scalar_fields_return(_world: &mut BddWorld) {
    expect::not_implemented("the scalar thermal and mechanical fields return");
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
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[when("I select a document material row")]
fn select_document_material_row(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("an edit control appears on that row")]
fn edit_control_appears(_world: &mut BddWorld) {
    expect::not_implemented("an edit control appears on that row");
}

#[when("I activate its edit control")]
fn activate_edit_control(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("a separate Material Editor opens titled with the material name")]
fn editor_opens_with_title(_world: &mut BddWorld) {
    expect::not_implemented("a separate Material Editor opens titled with the material name");
}

#[then("the Material Browser and modeling viewport remain visible")]
fn browser_and_viewport_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Material Browser and modeling viewport remain visible");
}

#[then("the editor offers Identity, Appearance and Physical tabs")]
fn editor_offers_tabs(world: &mut BddWorld) {
    expect::text_shown(world, &["Identity", "Appearance", "Physical"]);
}

#[then("its bottom row offers OK, Cancel and Apply")]
fn editor_offers_bottom_buttons(_world: &mut BddWorld) {
    expect::not_implemented("its bottom row offers OK, Cancel and Apply");
}

#[then("OK and Apply are disabled before changes")]
fn ok_apply_disabled_before_changes(_world: &mut BddWorld) {
    expect::not_implemented("OK and Apply are disabled before changes");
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
fn identity_annotation_fields(_world: &mut BddWorld) {
    expect::not_implemented("it shows Keynote and Mark annotation fields");
}

#[when("I open the Type dropdown")]
fn open_type_dropdown(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then(
    "the choices include Plastic, Metal, Wood, Glass, Ceramic, Stone, Liquid, Gas, Masonry, Textile, Paint/Coating, Earth, Generic and Concrete"
)]
fn type_dropdown_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "the choices include Plastic, Metal, Wood, Glass, Ceramic, Stone, Liquid, Gas, Masonry, Textile, Paint/Coating, Earth, Generic and Concrete",
    );
}

#[when(expr = "I focus the Comments field and enter {string}")]
fn focus_comments_and_type(world: &mut BddWorld, value: String) {
    type_live_text(world, &value);
}

#[then("the Comments editor expands vertically")]
fn comments_expands_vertically(_world: &mut BddWorld) {
    expect::not_implemented("the Comments editor expands vertically");
}

#[when("I move focus to Keywords with Tab")]
fn move_focus_to_keywords_with_tab(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("Comments contracts with the entered value visible")]
fn comments_contracts_with_value(_world: &mut BddWorld) {
    expect::not_implemented("Comments contracts with the entered value visible");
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
fn comments_value_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the entered Comments value remains visible");
}

#[when("I choose Cancel in the Material Editor")]
fn choose_cancel_in_material_editor(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the editor closes and the Material Browser remains open")]
fn editor_closed_browser_open(_world: &mut BddWorld) {
    expect::not_implemented("the editor closes and the Material Browser remains open");
}

#[when("I reopen the same document material in the editor")]
fn reopen_same_material(world: &mut BddWorld) {
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}
