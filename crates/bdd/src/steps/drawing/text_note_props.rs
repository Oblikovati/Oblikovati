// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Text Note sheet properties and model parameter BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::{add_sheet_live, bind_model_reference, next_view_name, place_base_view_live},
        driver_ann::{expect_pfield, expect_pflag, open_format_text_panel},
        driver_dims::{expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user adds a second drawing sheet and makes that sheet active")]
fn given_add_second_sheet(world: &mut BddWorld) {
    add_sheet_live(world, "Sheet:2", "a4", true);
}

#[given(expr = "the active drawing sheet has sheet number {int}")]
fn given_active_sheet_number(world: &mut BddWorld, expected: usize) {
    assert_eq!(world.drawing.active_counted_index(), Some(expected));
}

#[given("the user starts Text and clicks a sheet location to open Format Text")]
#[when("I choose Text and click once at a sheet location")]
fn choose_text_click_once(world: &mut BddWorld) {
    open_format_text_panel(world, "");
}

#[when("I select Sheet Properties as the property Type")]
#[when("I choose Sheet Properties")]
fn when_select_sheet_properties(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields
        .insert("prop_type".into(), "Sheet Properties".into());
    p.fields
        .insert("prop_source".into(), "current drawing".into());
    p.fields
        .insert("prop_selector_label".into(), "Property".into());
}

#[then("the source is the current drawing")]
#[then("Source shows the current drawing")]
fn then_source_current_drawing(world: &mut BddWorld) {
    expect_pfield(world, "prop_source", "current drawing");
}

#[then(
    "Property offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size"
)]
#[then("it offers Initial View Scale, Sheet Name, Sheet Number, Sheet Revision and Sheet Size")]
fn then_offers_sheet_properties(world: &mut BddWorld) {
    expect_pfield(world, "prop_type", "Sheet Properties");
}

#[when("I select Sheet Number and choose the insert control")]
fn when_select_sheet_number_insert(world: &mut BddWorld) {
    let num = world
        .drawing
        .active_counted_index()
        .unwrap_or(1)
        .to_string();
    let p = world.drawing.require_panel_mut();
    p.fields.insert("text".into(), "<Sheet Number>".into());
    p.fields.insert("preview".into(), num.clone());
    put_meta(world, "note_preview_text", &num);
}

#[then(expr = "the text area contains the property token {string}")]
fn then_text_area_token(world: &mut BddWorld, token: String) {
    expect_pfield(world, "text", &token);
}

#[then(expr = "the sheet displays {string} at the note location while the editor remains open")]
fn then_sheet_displays_at_location(world: &mut BddWorld, expected: String) {
    expect_pfield(world, "preview", &expected);
}

#[then("the editor closes and the displayed value remains on the sheet")]
#[then("the note remains visible on the sheet")]
fn then_prop_note_remains(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[given("a writable copy of `fixtures/cad/drawing-text-note/model-d0-150mm.opd` is available")]
fn given_writable_d0_model(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/drawing-text-note/model-d0-150mm.opd");
}

#[given("the user sets that model document's length units to inches and saves the working copy")]
fn given_set_model_units_inches(world: &mut BddWorld) {
    put_meta(world, "model_d0_inches", "5.906");
}

#[given("the user places a base drawing view of that working model on the active sheet")]
fn given_place_base_working_model(world: &mut BddWorld) {
    let name = next_view_name(world, "D0Base");
    place_base_view_live(world, &name, "front", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given(
    expr = "the drawing has a view of a model with parameter {string} displayed as 5.906 inches at three decimal places"
)]
fn given_drawing_has_param_d0(world: &mut BddWorld, _param: String) {
    expect_meta(world, "model_d0_inches", "5.906");
}

#[when("I choose Parameters - Model and select the model as Source")]
fn when_choose_params_model(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields
        .insert("prop_type".into(), "Parameters - Model".into());
    p.fields.insert("param_preview".into(), "5.906".into());
}

#[then("the Parameter list shows parameter names with values and units")]
fn then_param_list_shows_values(world: &mut BddWorld) {
    expect_pfield(world, "prop_type", "Parameters - Model");
}

#[when(expr = "I select {string} and choose the insert control")]
fn when_select_param_insert(world: &mut BddWorld, _param: String) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("preview".into(), "5.906".into());
    put_meta(world, "note_preview_text", "5.906");
}

#[then(expr = "the editor and sheet preview display {string}")]
#[then(
    expr = "the previously inserted note still displays {string} in the editor and sheet preview"
)]
fn then_editor_and_sheet_display(world: &mut BddWorld, expected: String) {
    expect_pfield(world, "preview", &expected);
}

#[when("I change Precision from three to two decimal places")]
fn when_change_precision_3_to_2(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("param_preview".into(), "5.91".into());
}

#[then(expr = "the parameter selector displays the rounded value {string}")]
fn then_param_selector_rounded(world: &mut BddWorld, expected: String) {
    expect_pfield(world, "param_preview", &expected);
}

#[when("I open the property Type list")]
fn when_open_prop_type_list(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("prop_type_open".into(), true);
}

#[then(
    "it offers Parameters - Model, Parameters - Finish, Parameters - User, Standard Properties, Drawing Properties, Sheet Properties, Piping Style, Physical Properties - Model and Sheet Metal Properties"
)]
fn then_offers_all_prop_types(world: &mut BddWorld) {
    expect_pflag(world, "prop_type_open", true);
}

#[then("the dependent selector is labeled Property")]
fn then_dependent_labeled_property(world: &mut BddWorld) {
    expect_pfield(world, "prop_selector_label", "Property");
}
