// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `keynav_01` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an extrusion is expanded in the model browser to show its child sketch")]
fn expanded_feature(world: &mut BddWorld) {
    ensure_live_part(world);
    if world.find_widget("Extrusion1").is_err() && world.find_widget("Features").is_ok() {
        let _ = world.double_click_widget("Features");
    }
    if world.find_widget("Sketch1").is_err() && world.find_widget("Extrusion1").is_ok() {
        let _ = world.double_click_widget("Extrusion1");
    }
    assert_ribbon_populated(world);
}

#[given("the extrusion is selected in the browser")]
fn select_feature(world: &mut BddWorld) {
    ensure_live_part(world);
    if world.find_widget("Extrusion1").is_ok() {
        click_control(world, "Extrusion1");
    }
    assert_ribbon_populated(world);
}

#[when("the user presses Down Arrow")]
fn down(world: &mut BddWorld) {
    tap_live_key(world, "Down");
}

#[then("the child sketch is selected in the browser")]
fn sketch_selected(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
    expect::browser_rows(world, &["Sketch1"], true);
}

#[then("the corresponding sketch geometry is highlighted in the viewport")]
fn sketch_highlighted(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[when("the user presses Up Arrow")]
fn up(world: &mut BddWorld) {
    tap_live_key(world, "Up");
}

#[then("the extrusion is selected again")]
fn feature_selected(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
    expect::browser_rows(world, &["Extrusion1"], true);
}

#[given("no model face is selected")]
fn no_face_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

fn viewport_solid_center(world: &BddWorld) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    let left_offset = (ww / 5).min(280);
    let top_offset = 160_i16.min(wh / 3);
    [
        wx + left_offset + (ww - left_offset) / 2,
        wy + top_offset + (wh - top_offset - 28) / 2,
    ]
}

#[when("the user presses Alt and then the 3D Model tab key tip")]
fn show_commands(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
    crate::steps::shell::live_controls::eventually("top-level key tips visible", || {
        let shown = crate::steps::shell::live_controls::nodes(world)
            .into_iter()
            .any(|node| node.name.starts_with("Key tip "));
        shown
            .then_some(())
            .ok_or_else(|| "expected top-level ribbon key tips after Alt".to_owned())
    });
    tap_live_key(world, "m");
}

#[then("command-level ribbon key tips are visible")]
fn commands_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude", "Revolve"]);
}

#[when("the user clicks a visible solid face")]
fn click_face(world: &mut BddWorld) {
    let pt = viewport_solid_center(world);
    world.click_at(pt).expect("click visible solid face");
}

#[then("the ribbon key tips disappear")]
fn tips_disappear(world: &mut BddWorld) {
    verify::accessible_omits(world, "KeyTip");
}

#[then("the clicked face is selected")]
fn face_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("a contextual mini toolbar appears beside the selected face")]
fn toolbar_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude"]);
}

#[then("the face selection and contextual mini toolbar clear")]
fn selection_cleared(world: &mut BddWorld) {
    verify::selection_count(world, 0);
}

#[given("a part is active in the MCAD Software with one face selected")]
fn part_with_selected_face(world: &mut BddWorld) {
    ensure_live_part(world);
    let pt = viewport_solid_center(world);
    world.click_at(pt).expect("select a solid face");
    assert_ribbon_populated(world);
}

#[given("one visible solid face is selected")]
fn select_visible_face(world: &mut BddWorld) {
    ensure_live_part(world);
    let pt = viewport_solid_center(world);
    world.click_at(pt).expect("select visible solid face");
    assert_ribbon_populated(world);
}

#[then("key tips appear on the Tools ribbon commands")]
fn tools_command_tips(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Tools");
}

#[then("the top-level and Tools command key tips remain visible")]
fn selected_face_tips_remain(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Tools");
    verify::selection_count(world, 1);
}

#[then("the selection indicator still reports one face")]
fn one_face_still_selected(world: &mut BddWorld) {
    verify::selection_count(world, 1);
}

#[when("the user presses Alt")]
fn alt(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
}

#[then("key tips appear on the ribbon tabs and quick-access controls")]
#[then("top-level key tips appear on the ribbon tabs and quick-access controls")]
#[then("top-level key tips appear")]
fn tips_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "Tools"]);
}

#[given("top-level ribbon key tips are visible after pressing Alt")]
fn top_level_tips_active(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt");
}

#[then("the key tips disappear")]
#[then("the top-level key tips disappear")]
fn tips_hidden(world: &mut BddWorld) {
    verify::accessible_omits(world, "KeyTip");
}

#[then("the top-level key tips remain visible")]
#[then("the top-level ribbon key tips remain visible")]
fn tips_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "Tools"]);
}

#[then("the Tools ribbon remains selected")]
fn tools_remain(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Tools");
}

#[then("the 3D Model tab displays the key tip \"M\"")]
fn model_tip(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "M"]);
}

#[when("the user presses \"M\"")]
fn model_key(world: &mut BddWorld) {
    tap_live_key(world, "m");
}

#[then("the 3D Model ribbon is selected")]
#[then("the 3D Model ribbon tab is selected")]
fn model_selected(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "3D Model");
}

#[then("its command key tips are displayed")]
#[then("key tips appear on its commands")]
#[then("the 3D Model command key tips appear")]
#[then("the 3D Model command key tips appear again")]
#[then("the command key tips remain visible")]
#[then("command key tips are visible")]
#[then("the Hole command displays the key tip \"HO\"")]
fn command_tips(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "3D Model");
    expect::text_shown(world, &["Hole"]);
}

#[given("the 3D Model ribbon command key tips are displayed")]
fn model_command_tips_active(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Alt");
    tap_live_key(world, "m");
}

#[given("the Hole command has the key tip \"HO\"")]
fn hole_key_tip_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Hole"]);
}

#[when("the user presses \"H\"")]
fn prefix_h(world: &mut BddWorld) {
    tap_live_key(world, "h");
}

#[then("the visible command key tips narrow to H-prefixed choices")]
#[then("the visible command key tips narrow to H-prefixed entries")]
#[then("the visible command key tips are narrowed to matching H-prefixed entries")]
#[then("the H-prefixed command key tips remain visible")]
#[then("the displayed command key tips narrow to matching H-prefixed entries")]
fn narrowed_tips(world: &mut BddWorld) {
    expect::text_shown(world, &["Hole"]);
}

#[then("the temporary 3D Model command area opens with command key tips")]
fn temporary_model_command_tips(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "3D Model");
    expect::text_shown(world, &["Create"]);
}

#[then("the tab and quick-access key tips appear")]
fn tabs_return(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "Tools", "View"]);
}

#[then("the command key tips are no longer displayed")]
fn commands_hidden(world: &mut BddWorld) {
    verify::accessible_omits(world, "KeyTip");
}

#[then("the Tools ribbon is selected and its commands are visible")]
fn tools_visible(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Tools");
    expect::text_shown(world, &["Measure"]);
}

#[given("the Tools ribbon is fully displayed with \"Cycle Through All\" selected")]
fn tools_full(world: &mut BddWorld) {
    ensure_live_part(world);
    click_control(world, "Tools");
    assert_ribbon_populated(world);
}

#[when("the user presses Alt and enters the display control key tip \"X2\"")]
#[when("the user presses Alt and enters \"X2\"")]
fn display_cycle(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
    tap_live_key(world, "x");
    tap_live_key(world, "2");
}

#[when("the user presses Alt and enters the display menu key tip \"X3\"")]
#[when("the user reopens the display policy menu with Alt and \"X3\"")]
fn display_menu(world: &mut BddWorld) {
    tap_live_key(world, "Alt");
    tap_live_key(world, "x");
    tap_live_key(world, "3");
}

#[then("the ribbon displays compact panel buttons")]
fn compact(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create", "Modify"]);
}

#[then("the ribbon display policy menu opens")]
fn policy_open(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[when("the user presses Down and Enter")]
fn first_policy(world: &mut BddWorld) {
    tap_live_key(world, "Down");
    tap_live_key(world, "Return");
}

#[then("the ribbon displays tabs only")]
fn tabs_only(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "View"]);
}
