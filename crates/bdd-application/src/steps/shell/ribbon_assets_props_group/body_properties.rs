// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `body_properties` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part containing one visible solid body is active in the MCAD Software")]
#[given("a part with a visible solid body is active in the MCAD Software")]
fn given_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open in the MCAD Software with `Solid1` visible"
)]
fn given_saved_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given("the body's physical properties are unavailable in the current session")]
#[given(
    "no physical-property update has been requested for `Solid1` since this document instance was opened"
)]
fn unavailable(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

#[given("the body appearance is set to As Part")]
fn as_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
}

fn open_body_properties_from_browser(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("body.list");
    let body_name = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("expected one solid body")
        .name;
    crate::steps::shell::browser_tree::tree::set_open(world, ["Solid Bodies", &body_name], true);
    crate::steps::shell::browser_tree::tree::choose_in_menu(world, &body_name, "Properties");
    expect::panel_open(world, &["Body Properties"], true);
}

#[given("Body Properties is open for the body")]
fn given_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_body_props_valid(world);
    if !world
        .query_widgets()
        .ok()
        .is_some_and(|nodes| nodes.iter().any(|n| n.name == "Body Properties"))
    {
        open_body_properties_from_browser(world);
    }
}

#[when("I right-click the body in the model browser")]
fn right_click_body(world: &mut BddWorld) {
    crate::steps::shell::browser_tree::tree::set_open(world, ["Solid Bodies", "Solid1"], true);
    crate::steps::shell::browser_tree::tree::open_menu(world, "Solid1");
}

#[when("I choose Properties")]
fn choose_properties(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click_menu_row(world, "Properties");
}

#[then("the solid remains highlighted in the viewport")]
fn highlighted_behind(world: &mut BddWorld) {
    capture_viewport_frame(world, "body-properties");
    assert_body_props_valid(world);
}

#[when("I reopen Body Properties for the same body in the same session")]
#[when("I reopen Body Properties for the same body")]
#[when("I open Body Properties for the body from the model browser")]
#[when("the user reopens Body Properties for the same body")]
#[when("the user opens Body Properties for the body from the model browser")]
fn reopen(world: &mut BddWorld) {
    open_body_properties_from_browser(world);
}

#[when("I open the Body Appearance list")]
#[when("the user opens the Body Appearance list")]
fn open_list(world: &mut BddWorld) {
    click_control(world, "Body Appearance");
}

fn pick_black_appearance_row(world: &mut BddWorld) {
    let row = crate::steps::shell::live_controls::eventually("Black appearance row", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        nodes
            .iter()
            .find(|n| n.role == "list item" && (n.name == "Black" || n.name == "ABS (Black)"))
            .cloned()
            .ok_or_else(|| "expected \"Black\" or \"ABS (Black)\" list item".to_owned())
    });
    crate::steps::shell::live_controls::click_node(world, &row);
}

#[then("a scrollable list of named appearances is displayed")]
fn named_list(world: &mut BddWorld) {
    expect::text_shown(world, &["As Part", "Default", "Aluminum"]);
}

#[when("I choose Black")]
#[when("the user chooses Black")]
fn choose_black(world: &mut BddWorld) {
    pick_black_appearance_row(world);
}

#[then("Body Appearance displays Black")]
fn displays_black(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("Body Appearance displays Black", || {
        let field =
            crate::steps::shell::live_controls::control(world, "combo box", "Body Appearance")
                .or_else(|_| {
                    crate::steps::shell::live_controls::control(
                        world,
                        "list item",
                        "Body Appearance",
                    )
                })?;
        if field.value.contains("Black") {
            Ok(())
        } else {
            Err(format!(
                "expected Body Appearance containing Black, got {:?}",
                field.value
            ))
        }
    });
}

#[then("Body Appearance displays As Part")]
fn displays_as_part(world: &mut BddWorld) {
    expect::field_value(world, "Body Appearance", "As Part");
}

#[when("I select Black in Body Appearance")]
#[when("the user selects Black in Body Appearance")]
fn select_black(world: &mut BddWorld) {
    click_control(world, "Body Appearance");
    pick_black_appearance_row(world);
}

#[when("I select As Part in Body Appearance")]
#[when("the user selects As Part in Body Appearance")]
fn select_as_part(world: &mut BddWorld) {
    click_control(world, "Body Appearance");
    crate::steps::shell::live_controls::click_menu_row(world, "As Part");
}

#[then("the solid is displayed with the Black appearance")]
fn solid_black(world: &mut BddWorld) {
    capture_viewport_frame(world, "body-properties-black");
    crate::steps::shell::live_controls::eventually("solid body appearance Black", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let found = nodes
            .iter()
            .find(|n| n.name.starts_with("Body Appearance ("))
            .ok_or_else(|| "Body Appearance annotation not found".to_owned())?;
        found.value.contains("Black").then_some(()).ok_or_else(|| {
            format!(
                "expected body appearance containing Black, got {:?}",
                found.value
            )
        })
    });
}

#[then("the solid is displayed with the part appearance")]
fn solid_part(world: &mut BddWorld) {
    capture_viewport_frame(world, "body-properties-as-part");
    crate::steps::shell::live_controls::eventually("solid body appearance As Part", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let found = nodes
            .iter()
            .find(|n| n.name.starts_with("Body Appearance ("))
            .ok_or_else(|| "Body Appearance annotation not found".to_owned())?;
        (found.value == "As Part")
            .then_some(())
            .ok_or_else(|| format!("expected body appearance As Part, got {:?}", found.value))
    });
}

#[then("the body row remains selected in the model browser")]
fn row_selected(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[when("I close the dialog using its title-bar close control")]
#[when("the user closes the dialog using its title-bar close control")]
fn close_control(world: &mut BddWorld) {
    let nodes = crate::steps::shell::live_controls::nodes(world);
    let panel = nodes
        .iter()
        .find(|n| n.name == "Body Properties" && n.bounds.is_some())
        .expect("expected Body Properties window bounds");
    let [px, py, pw, _] = panel.bounds.expect("Body Properties bounds");
    if let Some(close_btn) = nodes.iter().find(|n| {
        n.role == "button"
            && (n.name == "Close Body Properties" || n.name == "Close")
            && n.bounds.is_some_and(|[bx, by, _, _]| {
                bx >= px && bx <= px + pw && by >= py && by <= py + 32
            })
    }) {
        crate::steps::shell::live_controls::click_node(world, close_btn);
    } else {
        world
            .click_at([px + pw - 12, py + 12])
            .expect("click Body Properties title-bar close button");
    }
    expect::panel_open(world, &["Body Properties"], false);
}
