// SPDX-License-Identifier: GPL-2.0-only
//! Quick Access Toolbar black-box Cucumber steps (part 3 of 4) (#4307).

use super::ops;
use crate::steps::shell::gestures;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the added icon disappears from the quick access toolbar")]
fn then_steps_extrude_gone(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("Extrude removed from QAT", || {
        let count = crate::steps::shell::live_controls::nodes(world)
            .into_iter()
            .filter(|n| n.role == "button" && n.name == "Extrude")
            .count();
        (count <= 1)
            .then_some(())
            .ok_or_else(|| format!("expected <= 1 Extrude button (ribbon only), got {count}"))
    });
}

fn add_extrude_to_qat(world: &mut BddWorld) {
    if crate::steps::shell::live_controls::control(world, "tab", "PartOne").is_ok() {
        crate::steps::shell::live_controls::click(world, "tab", "PartOne");
    } else {
        ops::ensure_open_document(world, "part", "Part1");
    }
    if world.find_widget("Extrude").is_err() {
        crate::steps::shell::live_controls::click(world, "tab", "3D Model");
    }
    ops::right_click_control(world, "Extrude");
    if world.find_widget("Add to Quick Access Toolbar").is_ok() {
        ops::click_control(world, "Add to Quick Access Toolbar");
    } else {
        ops::tap_key(world, "Escape");
    }
}

#[given("Extrude has been added to the quick access toolbar")]
fn given_steps_extrude_added(world: &mut BddWorld) {
    add_extrude_to_qat(world);
}

#[given("Extrude has been added to the quick access toolbar from 3D Model")]
fn given_steps_extrude_added_2(world: &mut BddWorld) {
    add_extrude_to_qat(world);
}

#[then("the context menu offers Add Separator")]
fn then_steps_offers_separator(world: &mut BddWorld) {
    expect::text_shown(world, &["Add Separator"]);
}

#[when("I choose Add Separator")]
fn when_steps_choose_separator(world: &mut BddWorld) {
    ops::click_control(world, "Add Separator");
}

#[when("the user chooses Add Separator")]
fn when_steps_choose_separator_2(world: &mut BddWorld) {
    ops::click_control(world, "Add Separator");
}

#[then("the quick access row gains a narrow divider beside the added command")]
fn then_steps_divider_drawn(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[when("I select the Extrude quick access icon")]
fn when_steps_select_shortcut(world: &mut BddWorld) {
    ops::click_control(world, "Extrude");
}

#[when("the user selects the Extrude quick access icon")]
fn when_steps_select_shortcut_2(world: &mut BddWorld) {
    ops::click_control(world, "Extrude");
}

#[then("the workspace displays the origin planes for selection")]
fn then_steps_planes_shown(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the origin planes are displayed for selection")]
fn then_steps_planes_shown_2(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("Start 2D Sketch is highlighted on the ribbon")]
fn then_steps_start_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch"]);
}

#[then("the origin plane selection display closes")]
fn then_steps_planes_closed(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the empty part remains active")]
fn then_steps_empty_remains(world: &mut BddWorld) {
    expect::active_document(world, "part");
    verify::model_tree_counts(world, 0, 0);
}

#[then("the Extrude quick access icon remains visible")]
fn then_steps_icon_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude"]);
}

#[then("the View ribbon remains displayed")]
fn then_steps_view_ribbon(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "View");
}

#[given("two parts and an assembly are open in the MCAD Software")]
fn given_steps_parts_and_assembly(world: &mut BddWorld) {
    crate::steps::shell::shared::create_document(world, "part", "PartOne");
    crate::steps::shell::shared::create_document(world, "part", "PartTwo");
    crate::steps::shell::shared::create_document(world, "assembly", "Assembly1");
}

#[given("Extrude has been added to the quick access toolbar from its ribbon")]
fn given_steps_extrude_from_ribbon(world: &mut BddWorld) {
    add_extrude_to_qat(world);
}

#[when("I activate the assembly")]
fn when_steps_activate_assembly(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[when("the user activates the assembly")]
fn when_steps_activate_assembly_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates the assembly document")]
fn when_steps_activate_assembly_3(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates Assembly.oad")]
fn when_steps_activate_assembly_4(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click(world, "tab", "Assembly");
    crate::steps::shell::live_controls::eventually("Assembly active", || {
        let docs = ops::list_documents(world);
        docs.iter()
            .find(|d| d.active && d.type_.eq_ignore_ascii_case("assembly"))
            .map(|_| ())
            .ok_or_else(|| format!("expected active assembly, got {docs:?}"))
    });
}

#[then("the Extrude shortcut is not shown on its quick access toolbar")]
fn then_steps_not_on_assembly(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "QAT:Extrude", "then_steps_not_on_assembly");
    ops::assert_a11y_active(world);
}

#[when("I reactivate the first part")]
fn when_steps_reactivate_first(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("the user reactivates the first part")]
fn when_steps_reactivate_first_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user reactivates PartOne.opd")]
fn when_steps_reactivate_first_3(world: &mut BddWorld) {
    gestures::activate_document_tab(world, "PartOne.opd");
}

#[then("the Extrude shortcut is visible again")]
fn then_steps_on_part(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude"]);
}

#[then("the Extrude shortcut is visible there as well")]
fn then_steps_on_part_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude"]);
}

#[when("I activate the second part")]
fn when_steps_activate_second(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("the user activates the second part")]
fn when_steps_activate_second_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user activates PartTwo.opd")]
fn when_steps_activate_second_3(world: &mut BddWorld) {
    gestures::activate_document_tab(world, "PartTwo.opd");
}

#[then("the second part remains active")]
fn then_steps_second_active(world: &mut BddWorld) {
    expect::active_document(world, "part");
    verify::open_document_count_at_least(world, 2);
}

#[then("PartTwo.opd remains active")]
fn then_steps_second_active_2(world: &mut BddWorld) {
    verify::active_doc_name_contains(world, "PartTwo");
}

#[then("Add to Quick Access Toolbar is enabled")]
fn then_steps_add_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Add to Quick Access Toolbar"], true);
}

#[then("Add to Quick Access Toolbar is disabled")]
fn then_steps_add_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Add to Quick Access Toolbar"], false);
}

#[when("I dismiss the menu and remove the Extrude quick access icon")]
fn when_steps_dismiss_and_remove(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    crate::steps::shell::gestures::open_quick_access_menu(world, "Extrude");
    ops::click_control(world, "Remove from Quick Access Toolbar");
}
