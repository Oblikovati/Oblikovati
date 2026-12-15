// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_a` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the editor is open for the captured isotropic material")]
fn assert_open_for_isotropic_material(world: &mut BddWorld) {
    step_op(
        world,
        "material_editor",
        "assert_open_for_isotropic_material",
    );
}

#[when("I choose Physical")]
fn choose_physical_tab(world: &mut BddWorld) {
    step_op(world, "material_editor", "choose_physical_tab");
}

#[given("the user selects the Generic document material, opens its editor and selects Physical")]
fn given_open_on_physical(world: &mut BddWorld) {
    step_op(world, "material_editor", "given_open_on_physical");
}

#[given("the Physical tab displays an isotropic material")]
#[then("Behavior displays Isotropic")]
fn behavior_displays_isotropic(world: &mut BddWorld) {
    step_op(world, "material_editor", "behavior_displays_isotropic");
    step_check(world, "material_editor", "behavior_displays_isotropic");
}

#[then(
    "Basic Thermal includes thermal conductivity, specific heat and thermal expansion coefficient"
)]
fn basic_thermal_isotropic(world: &mut BddWorld) {
    step_check(world, "material_editor", "basic_thermal_isotropic");
}

#[when("I expand Mechanical and Strength")]
fn expand_mechanical_and_strength(world: &mut BddWorld) {
    step_op(world, "material_editor", "expand_mechanical_and_strength");
}

#[then(
    "Mechanical shows Young's modulus, Poisson's ratio, shear modulus, density and damping coefficient"
)]
fn mechanical_isotropic(world: &mut BddWorld) {
    step_check(world, "material_editor", "mechanical_isotropic");
}

#[then("Strength shows yield strength, tensile strength and a Thermally Treated checkbox")]
fn strength_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "strength_fields");
}

#[then("applicable numeric fields show units and increment and decrement controls")]
fn numeric_fields_units_and_steppers(world: &mut BddWorld) {
    step_check(
        world,
        "material_editor",
        "numeric_fields_units_and_steppers",
    );
}

#[when("I open Behavior")]
fn open_behavior(world: &mut BddWorld) {
    step_op(world, "material_editor", "open_behavior");
}

#[then("it offers Isotropic, Orthotropic and Transverse Isotropic")]
fn behavior_choices(world: &mut BddWorld) {
    step_check(world, "material_editor", "behavior_choices");
}

#[when("I choose Orthotropic")]
fn choose_orthotropic(world: &mut BddWorld) {
    step_op(world, "material_editor", "choose_orthotropic");
}

#[then("thermal expansion and conductivity have X, Y and Z fields")]
fn orthotropic_thermal_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "orthotropic_thermal_fields");
}

#[then("directional mechanical fields are displayed")]
fn orthotropic_mechanical_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "orthotropic_mechanical_fields");
}

#[then("the property area can scroll when its content exceeds the available height")]
fn property_area_scrolls(world: &mut BddWorld) {
    step_check(world, "material_editor", "property_area_scrolls");
}

#[when("I choose Isotropic")]
fn choose_isotropic(world: &mut BddWorld) {
    step_op(world, "material_editor", "choose_isotropic");
}

#[then("the scalar thermal and mechanical fields return")]
fn scalar_fields_return(world: &mut BddWorld) {
    step_check(world, "material_editor", "scalar_fields_return");
}

#[given(
    "a disposable copy of `fixtures/cad/material-editor/solid-generic-appearance.opd` is open in a fresh MCAD Software session"
)]
fn open_fixture_copy(world: &mut BddWorld) {
    step_op(world, "material_editor", "open_fixture_copy");
}

#[given(expr = "the document material named {string} is assigned to the part")]
fn document_material_assigned(world: &mut BddWorld, name: String) {
    set_kv(world, "material_editor.document_material_assigned", name);
    step_op(world, "material_editor", "document_material_assigned");
}

#[given("the user opens the Material Browser")]
fn user_opens_material_browser(world: &mut BddWorld) {
    step_op(world, "material_editor", "user_opens_material_browser");
}

#[when("I select a document material row")]
fn select_document_material_row(world: &mut BddWorld) {
    step_op(world, "material_editor", "select_document_material_row");
}

#[then("an edit control appears on that row")]
fn edit_control_appears(world: &mut BddWorld) {
    step_check(world, "material_editor", "edit_control_appears");
}

#[when("I activate its edit control")]
fn activate_edit_control(world: &mut BddWorld) {
    step_op(world, "material_editor", "activate_edit_control");
}

#[then("a separate Material Editor opens titled with the material name")]
fn editor_opens_with_title(world: &mut BddWorld) {
    step_check(world, "material_editor", "editor_opens_with_title");
}

#[then("the Material Browser and modeling viewport remain visible")]
fn browser_and_viewport_visible(world: &mut BddWorld) {
    step_check(world, "material_editor", "browser_and_viewport_visible");
}

#[then("the editor offers Identity, Appearance and Physical tabs")]
fn editor_offers_tabs(world: &mut BddWorld) {
    step_check(world, "material_editor", "editor_offers_tabs");
}

#[then("its bottom row offers OK, Cancel and Apply")]
fn editor_offers_bottom_buttons(world: &mut BddWorld) {
    step_check(world, "material_editor", "editor_offers_bottom_buttons");
}

#[then("OK and Apply are disabled before changes")]
fn ok_apply_disabled_before_changes(world: &mut BddWorld) {
    step_check(world, "material_editor", "ok_apply_disabled_before_changes");
}

#[given("the user selects the Generic document material and opens its editor")]
fn given_open_generic_editor(world: &mut BddWorld) {
    step_op(world, "material_editor", "given_open_generic_editor");
}

#[given("the user selects the Generic document material, opens its editor and selects Identity")]
fn given_open_on_identity(world: &mut BddWorld) {
    step_op(world, "material_editor", "given_open_on_identity");
}

#[given("the material editor is open on Identity")]
fn assert_open_on_identity(world: &mut BddWorld) {
    step_op(world, "material_editor", "assert_open_on_identity");
}

#[then("it shows Name, Description, Type, Comments and Keywords")]
fn identity_descriptive_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "identity_descriptive_fields");
}

#[then("it shows Manufacturer, Model, Cost and URL")]
fn identity_product_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "identity_product_fields");
}

#[then("it shows Keynote and Mark annotation fields")]
fn identity_annotation_fields(world: &mut BddWorld) {
    step_check(world, "material_editor", "identity_annotation_fields");
}

#[when("I open the Type dropdown")]
fn open_type_dropdown(world: &mut BddWorld) {
    step_op(world, "material_editor", "open_type_dropdown");
}

#[then(
    "the choices include Plastic, Metal, Wood, Glass, Ceramic, Stone, Liquid, Gas, Masonry, Textile, Paint/Coating, Earth, Generic and Concrete"
)]
fn type_dropdown_choices(world: &mut BddWorld) {
    step_check(world, "material_editor", "type_dropdown_choices");
}

#[when(expr = "I focus the Comments field and enter {string}")]
fn focus_comments_and_type(world: &mut BddWorld, value: String) {
    set_kv(world, "material_editor.focus_comments_and_type", value);
    step_op(world, "material_editor", "focus_comments_and_type");
}

#[then("the Comments editor expands vertically")]
fn comments_expands_vertically(world: &mut BddWorld) {
    step_check(world, "material_editor", "comments_expands_vertically");
}

#[when("I move focus to Keywords with Tab")]
fn move_focus_to_keywords_with_tab(world: &mut BddWorld) {
    step_op(world, "material_editor", "move_focus_to_keywords_with_tab");
}

#[then("Comments contracts with the entered value visible")]
fn comments_contracts_with_value(world: &mut BddWorld) {
    step_check(world, "material_editor", "comments_contracts_with_value");
}

#[given(
    expr = "the user opens the Generic document material editor on Identity, enters {string} in Comments and moves focus out of the field"
)]
fn given_comments_edited(world: &mut BddWorld, value: String) {
    set_kv(world, "material_editor.given_comments_edited", value);
    step_op(world, "material_editor", "given_comments_edited");
}

#[given("I have changed Comments and moved focus out of the field")]
fn assert_comments_changed(world: &mut BddWorld) {
    step_op(world, "material_editor", "assert_comments_changed");
}

#[then("the editor remains open")]
fn editor_remains_open(world: &mut BddWorld) {
    step_check(world, "material_editor", "editor_remains_open");
}

#[then("the entered Comments value remains visible")]
fn comments_value_remains_visible(world: &mut BddWorld) {
    step_check(world, "material_editor", "comments_value_remains_visible");
}

#[when("I choose Cancel in the Material Editor")]
fn choose_cancel_in_material_editor(world: &mut BddWorld) {
    step_op(world, "material_editor", "choose_cancel_in_material_editor");
}

#[then("the editor closes and the Material Browser remains open")]
fn editor_closed_browser_open(world: &mut BddWorld) {
    step_check(world, "material_editor", "editor_closed_browser_open");
}

#[when("I reopen the same document material in the editor")]
fn reopen_same_material(world: &mut BddWorld) {
    step_op(world, "material_editor", "reopen_same_material");
}
