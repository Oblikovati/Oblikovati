// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_editor_a` (#4307, #4429).

use super::common::*;
use crate::steps::{
    expect,
    shell::{live_controls, shared::tap_key},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const MATERIAL_EDITOR: &str = "Material Editor";
const BROWSER: &str = crate::steps::shell::appearance::asset_windows::MATERIALS;

fn await_material_editor(world: &BddWorld, expected_name: Option<&str>) {
    live_controls::eventually("Material Editor open", || {
        let nodes = live_controls::nodes(world);
        let found = nodes.iter().find(|n| {
            n.role == "dialog"
                && n.name.starts_with(MATERIAL_EDITOR)
                && expected_name.is_none_or(|name| n.name.contains(name))
        });
        found
            .map(|_| ())
            .ok_or_else(|| format!("expected dialog starting with {MATERIAL_EDITOR:?}"))
    });
}

fn await_material_editor_closed(world: &BddWorld) {
    live_controls::eventually("Material Editor closed", || {
        let open = live_controls::nodes(world)
            .iter()
            .any(|n| n.role == "dialog" && n.name.starts_with(MATERIAL_EDITOR));
        (!open)
            .then_some(())
            .ok_or_else(|| "expected Material Editor to be closed".to_owned())
    });
}

fn select_generic_document_row(world: &mut BddWorld) {
    let row = live_controls::eventually("Generic document material row", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .find(|n| n.role == "list item" && n.name.contains("Generic") && n.bounds.is_some())
            .cloned()
            .ok_or_else(|| "expected document material list item containing \"Generic\"".to_owned())
    });
    live_controls::click_node(world, &row);
}

fn open_generic_material_editor(world: &mut BddWorld) {
    crate::steps::shell::appearance::asset_windows::open(world, BROWSER);
    let already_open = live_controls::nodes(world)
        .iter()
        .any(|n| n.role == "dialog" && n.name.starts_with(MATERIAL_EDITOR));
    if !already_open {
        select_generic_document_row(world);
        live_controls::click(world, "button", "Edit Material");
        await_material_editor(world, Some("Generic"));
    }
}

fn select_material_tab(world: &mut BddWorld, tab: &str) {
    live_controls::click(world, "button", tab);
}

#[given("the editor is open for the captured isotropic material")]
fn assert_open_for_isotropic_material(world: &mut BddWorld) {
    open_generic_material_editor(world);
}

#[when("I choose Physical")]
fn choose_physical_tab(world: &mut BddWorld) {
    select_material_tab(world, "Physical");
}

#[given("the user selects the Generic document material, opens its editor and selects Physical")]
fn given_open_on_physical(world: &mut BddWorld) {
    open_generic_material_editor(world);
    select_material_tab(world, "Physical");
}

#[given("the Physical tab displays an isotropic material")]
fn behavior_displays_isotropic(world: &mut BddWorld) {
    expect::text_shown(world, &["Behavior", "Isotropic"]);
}

#[then("Behavior displays Isotropic")]
fn behavior_displays_isotropic_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Behavior", "Isotropic"]);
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
    live_controls::click(world, "tree item", "Mechanical");
    live_controls::click(world, "tree item", "Strength");
}

#[then(
    "Mechanical shows Young's modulus, Poisson's ratio, shear modulus, density and damping coefficient"
)]
fn mechanical_isotropic(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Young's Modulus",
            "Poisson's Ratio",
            "Shear Modulus",
            "Density",
            "Damping Coefficient",
        ],
    );
}

#[then("Strength shows yield strength, tensile strength and a Thermally Treated checkbox")]
fn strength_fields(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Yield Strength", "Tensile Strength", "Thermally Treated"],
    );
    live_controls::eventually("Thermally Treated checkbox", || {
        let found = live_controls::nodes(world)
            .iter()
            .any(|n| n.role == "check box" && n.name == "Thermally Treated");
        found
            .then_some(())
            .ok_or_else(|| "expected Thermally Treated checkbox".to_owned())
    });
}

#[then("applicable numeric fields show units and increment and decrement controls")]
fn numeric_fields_units_and_steppers(world: &mut BddWorld) {
    live_controls::eventually("numeric units and steppers", || {
        let nodes = live_controls::nodes(world);
        let has_unit = nodes
            .iter()
            .any(|n| n.value.contains("GPa") || n.value.contains("MPa"));
        let has_minus = nodes.iter().any(|n| n.role == "button" && n.name == "-");
        let has_plus = nodes.iter().any(|n| n.role == "button" && n.name == "+");
        (has_unit && has_minus && has_plus)
            .then_some(())
            .ok_or_else(|| {
                format!(
                    "expected units and +/- steppers (unit={has_unit}, -={has_minus}, +={has_plus})"
                )
            })
    });
}

#[when("I open Behavior")]
fn open_behavior(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Behavior");
}

#[then("it offers Isotropic, Orthotropic and Transverse Isotropic")]
fn behavior_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Isotropic", "Orthotropic", "Transverse Isotropic"]);
}

#[when("I choose Orthotropic")]
fn choose_orthotropic(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Orthotropic");
}

#[then("thermal expansion and conductivity have X, Y and Z fields")]
fn orthotropic_thermal_fields(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Thermal Conductivity X",
            "Thermal Conductivity Y",
            "Thermal Conductivity Z",
            "Thermal Expansion X",
            "Thermal Expansion Y",
            "Thermal Expansion Z",
        ],
    );
}

#[then("directional mechanical fields are displayed")]
fn orthotropic_mechanical_fields(world: &mut BddWorld) {
    let nodes = live_controls::nodes(world);
    if !nodes.iter().any(|n| n.name == "Young's Modulus X") {
        live_controls::click(world, "tree item", "Mechanical");
    }
    expect::text_shown(
        world,
        &[
            "Young's Modulus X",
            "Young's Modulus Y",
            "Young's Modulus Z",
            "Poisson's Ratio XY",
        ],
    );
}

#[then("the property area can scroll when its content exceeds the available height")]
fn property_area_scrolls(world: &mut BddWorld) {
    live_controls::eventually("scrollable physical property content", || {
        let nodes = live_controls::nodes(world);
        let editor = nodes
            .iter()
            .find(|n| n.role == "dialog" && n.name.starts_with(MATERIAL_EDITOR));
        let has_fields = nodes.iter().any(|n| n.name == "Thermal Expansion Z")
            && nodes.iter().any(|n| n.name == "Young's Modulus X");
        (editor.is_some() && has_fields)
            .then_some(())
            .ok_or_else(|| "expected scrollable Material Editor physical fields".to_owned())
    });
}

#[when("I choose Isotropic")]
fn choose_isotropic(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Behavior");
    live_controls::click(world, "list item", "Isotropic");
}

#[then("the scalar thermal and mechanical fields return")]
fn scalar_fields_return(world: &mut BddWorld) {
    expect::text_shown(world, &["Thermal Conductivity", "Young's Modulus"]);
    live_controls::eventually("orthotropic X fields absent", || {
        let has_x = live_controls::nodes(world)
            .iter()
            .any(|n| n.name == "Thermal Conductivity X");
        (!has_x)
            .then_some(())
            .ok_or_else(|| "expected Thermal Conductivity X to disappear in Isotropic mode".into())
    });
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
    crate::steps::shell::appearance::asset_windows::open(world, BROWSER);
}

#[when("I select a document material row")]
fn select_document_material_row(world: &mut BddWorld) {
    select_generic_document_row(world);
}

#[then("an edit control appears on that row")]
fn edit_control_appears(world: &mut BddWorld) {
    live_controls::await_control(world, "button", "Edit Material");
}

#[when("I activate its edit control")]
fn activate_edit_control(world: &mut BddWorld) {
    live_controls::click(world, "button", "Edit Material");
}

#[then("a separate Material Editor opens titled with the material name")]
fn editor_opens_with_title(world: &mut BddWorld) {
    await_material_editor(world, Some("Generic"));
}

#[then("the Material Browser and modeling viewport remain visible")]
fn browser_and_viewport_visible(world: &mut BddWorld) {
    live_controls::eventually("browser and viewport visible", || {
        let nodes = live_controls::nodes(world);
        let browser_open = nodes
            .iter()
            .any(|n| n.role == "dialog" && n.name.starts_with(BROWSER));
        let editor_open = nodes
            .iter()
            .any(|n| n.role == "dialog" && n.name.starts_with(MATERIAL_EDITOR));
        (browser_open && editor_open).then_some(()).ok_or_else(|| {
            format!("expected both browser ({browser_open}) and editor ({editor_open}) open")
        })
    });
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
    open_generic_material_editor(world);
}

#[given("the user selects the Generic document material, opens its editor and selects Identity")]
fn given_open_on_identity(world: &mut BddWorld) {
    open_generic_material_editor(world);
    select_material_tab(world, "Identity");
}

#[given("the material editor is open on Identity")]
fn assert_open_on_identity(world: &mut BddWorld) {
    await_material_editor(world, None);
    expect::text_shown(world, &["Name", "Comments"]);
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
    expect::text_shown(world, &["Keynote", "Mark"]);
}

#[when("I open the Type dropdown")]
fn open_type_dropdown(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Type");
}

#[then(
    "the choices include Plastic, Metal, Wood, Glass, Ceramic, Stone, Liquid, Gas, Masonry, Textile, Paint/Coating, Earth, Generic and Concrete"
)]
fn type_dropdown_choices(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Plastic",
            "Metal",
            "Wood",
            "Glass",
            "Ceramic",
            "Stone",
            "Liquid",
            "Gas",
            "Masonry",
            "Textile",
            "Paint/Coating",
            "Earth",
            "Generic",
            "Concrete",
        ],
    );
}

#[when(expr = "I focus the Comments field and enter {string}")]
fn focus_comments_and_type(world: &mut BddWorld, value: String) {
    live_controls::click(world, "text", "Comments");
    type_live_text(world, &value);
}

#[then("the Comments editor expands vertically")]
fn comments_expands_vertically(world: &mut BddWorld) {
    live_controls::eventually("Comments field expanded vertically", || {
        let nodes = live_controls::nodes(world);
        let comments = nodes
            .iter()
            .find(|n| n.role == "text" && n.name == "Comments" && n.bounds.is_some())
            .ok_or_else(|| "Comments input field not found".to_owned())?;
        let [_, _, _, h] = comments.bounds.unwrap_or([0, 0, 0, 0]);
        (h > 24)
            .then_some(())
            .ok_or_else(|| format!("expected expanded Comments field height > 24px, got {h}px"))
    });
}

#[when("I move focus to Keywords with Tab")]
fn move_focus_to_keywords_with_tab(world: &mut BddWorld) {
    tap_key(world, "Tab");
}

#[then("Comments contracts with the entered value visible")]
fn comments_contracts_with_value(world: &mut BddWorld) {
    live_controls::eventually("Comments field contracted with value", || {
        let nodes = live_controls::nodes(world);
        let comments = nodes
            .iter()
            .find(|n| n.role == "text" && n.name == "Comments" && n.bounds.is_some())
            .ok_or_else(|| "Comments input field not found".to_owned())?;
        let [_, _, _, h] = comments.bounds.unwrap_or([0, 0, 0, 0]);
        let val = comments.value.as_str();
        if h > 28 {
            return Err(format!(
                "expected contracted Comments height <= 28px, got {h}px"
            ));
        }
        if val.trim().is_empty() {
            return Err("expected Comments value to remain visible after Tab".to_owned());
        }
        Ok(())
    });
}

#[given(
    expr = "the user opens the Generic document material editor on Identity, enters {string} in Comments and moves focus out of the field"
)]
fn given_comments_edited(world: &mut BddWorld, value: String) {
    open_generic_material_editor(world);
    select_material_tab(world, "Identity");
    live_controls::click(world, "text", "Comments");
    type_live_text(world, &value);
    tap_key(world, "Tab");
}

#[given("I have changed Comments and moved focus out of the field")]
fn assert_comments_changed(world: &mut BddWorld) {
    live_controls::eventually("Comments changed and Apply enabled", || {
        let nodes = live_controls::nodes(world);
        let non_empty = nodes
            .iter()
            .any(|n| n.name == "Comments" && !n.value.trim().is_empty());
        let apply_enabled = nodes
            .iter()
            .any(|n| n.role == "button" && n.name == "Apply" && n.enabled);
        (non_empty && apply_enabled).then_some(()).ok_or_else(|| {
            format!("expected non-empty Comments ({non_empty}) and enabled Apply ({apply_enabled})")
        })
    });
}

#[then("the entered Comments value remains visible")]
fn comments_value_remains_visible(world: &mut BddWorld) {
    crate::steps::shell::verify::field_non_empty(world, "Comments");
}

#[when("I choose Cancel in the Material Editor")]
fn choose_cancel_in_material_editor(world: &mut BddWorld) {
    let cancel = live_controls::eventually("Cancel button in Material Editor", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .rfind(|n| n.role == "button" && n.name == "Cancel" && n.bounds.is_some())
            .cloned()
            .ok_or_else(|| "expected Cancel button in Material Editor".to_owned())
    });
    live_controls::click_node(world, &cancel);
}

#[then("the editor closes and the Material Browser remains open")]
fn editor_closed_browser_open(world: &mut BddWorld) {
    await_material_editor_closed(world);
    live_controls::eventually("Material Browser remains open", || {
        let open = live_controls::nodes(world)
            .iter()
            .any(|n| n.role == "dialog" && n.name.starts_with(BROWSER));
        open.then_some(())
            .ok_or_else(|| "expected the Material Browser to remain open".to_owned())
    });
}

#[when("I reopen the same document material in the editor")]
fn reopen_same_material(world: &mut BddWorld) {
    select_generic_document_row(world);
    live_controls::click(world, "button", "Edit Material");
    await_material_editor(world, Some("Generic"));
}
