// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Place/Edit Joint, Limits, orientation, and browser context menu (#4302).

use super::{
    fast_click as click_widget_live, open_edit_joint, open_place_joint, replace_field_text,
};
use crate::{steps::assembly::helpers::wait_for_widget, world::BddWorld};
use cucumber::when;

fn find_exact_widget_center(world: &BddWorld, label: &str) -> Option<[i16; 2]> {
    world
        .query_widgets()
        .ok()?
        .into_iter()
        .find(|n| n.name.eq_ignore_ascii_case(label) && n.role.contains("list"))
        .and_then(|n| n.center())
}

pub(super) fn select_joint_type_gui(world: &mut BddWorld, kind_name: &str) {
    let nodes = super::a11y_cache::query_cached(world);
    if let Some(pt) = nodes
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case(kind_name) && n.role.contains("list"))
        .and_then(|n| n.center())
    {
        super::invalidate_a11y_cache();
        world.click_at(pt).expect("click exact joint type item");
        std::thread::sleep(std::time::Duration::from_millis(40));
        return;
    }
    if let Some(pt) = crate::a11y::find_widget_by_name(&nodes, "Type:").and_then(|n| n.center()) {
        super::invalidate_a11y_cache();
        world.click_at(pt).expect("open Type combo");
    } else {
        super::fast_click(world, "Type:");
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        if let Some(pt) = find_exact_widget_center(world, kind_name) {
            super::invalidate_a11y_cache();
            world.click_at(pt).expect("click exact joint type item");
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "joint type option {kind_name:?} did not appear in Type list"
        );
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    std::thread::sleep(std::time::Duration::from_millis(40));
}

fn pick_origin_for_occ(world: &mut BddWorld, selector: Option<&str>, occ_idx: usize) {
    let occs = crate::steps::assembly::helpers::list_occurrences(world);
    let occ = occs
        .get(occ_idx)
        .or_else(|| occs.first())
        .expect("occurrence");
    let target = format!("YZ Plane ({})", occ.name);
    let mut nodes = super::a11y_cache::query_cached(world);
    if crate::a11y::find_widget_by_name(&nodes, &target).is_none() {
        super::expand_assembly_browser(world);
        nodes = world.query_widgets().unwrap_or_default();
    }
    if occ_idx > 0
        && crate::a11y::find_widget_by_name(&nodes, "XY Plane").is_some()
        && crate::a11y::find_widget_by_name(&nodes, &target)
            .and_then(|n| n.center())
            .is_some_and(|[_, y]| y > 880)
        && let Some(pt) = nodes
            .iter()
            .find(|n| n.name == "Origin" && n.role.contains("tree"))
            .and_then(|n| n.center())
    {
        super::invalidate_a11y_cache();
        world.click_at(pt).expect("collapse assembly Origin");
        std::thread::sleep(std::time::Duration::from_millis(50));
        nodes = world.query_widgets().unwrap_or_default();
    }
    if let Some(sel) = selector {
        let pt = crate::a11y::find_widget_by_name(&nodes, sel)
            .and_then(|n| n.center())
            .unwrap_or_else(|| {
                wait_for_widget(world, sel)
                    .center()
                    .expect("selector center")
            });
        super::invalidate_a11y_cache();
        world.click_at(pt).expect("click origin selector");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let pt = crate::a11y::find_widget_by_name(&nodes, &target)
        .and_then(|n| n.center())
        .unwrap_or_else(|| {
            wait_for_widget(world, &target)
                .center()
                .expect("target center")
        });
    super::invalidate_a11y_cache();
    world.click_at(pt).expect("click origin target");
}

fn click_last_widget(world: &mut BddWorld, name: &str) {
    let nodes = super::a11y_cache::query_cached(world);
    if let Some(center) = nodes
        .iter()
        .rev()
        .find(|n| n.name.eq_ignore_ascii_case(name))
        .and_then(|n| n.center())
    {
        super::invalidate_a11y_cache();
        world.click_at(center).expect("click last matching widget");
    } else {
        click_widget_live(world, name);
    }
}

#[when("the user chooses Joint on the Assemble ribbon")]
fn when_choose_joint_ribbon(world: &mut BddWorld) {
    open_place_joint(world);
}

#[when("the user hovers over Joint in the Assemble ribbon's Relationships panel")]
fn when_hover_joint_ribbon(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Joint");
    let center = node.center().expect("Joint ribbon widget bounds");
    world.drag_between(center, center, 1).expect("hover Joint");
}

#[when(
    regex = r#"^(?:the user cancels Place Joint|the user cancels Edit Joint|the user cancels the joint|cancels Edit Joint)$"#
)]
fn when_cancel_joint_dialog(world: &mut BddWorld) {
    let nodes = super::a11y_cache::query_cached(world);
    let has_combo = nodes
        .iter()
        .any(|n| n.name.eq_ignore_ascii_case("Slider") && n.role.contains("list"));
    let pt = crate::a11y::find_widget_by_name(&nodes, "Cancel")
        .and_then(|n| n.center())
        .unwrap_or_else(|| {
            wait_for_widget(world, "Cancel")
                .center()
                .expect("Cancel center")
        });
    super::invalidate_a11y_cache();
    world.click_at(pt).expect("click Cancel");
    if has_combo {
        std::thread::sleep(std::time::Duration::from_millis(50));
        world
            .click_at(pt)
            .expect("click Cancel after closing combo");
    }
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user clicks OK in Place Joint|chooses OK|the user confirms the joint|the user confirms the joint edit|the user confirms the edit)$"#
)]
fn when_confirm_joint(world: &mut BddWorld) {
    super::invalidate_a11y_cache();
    let ok = if world.assembly.active_dialog.as_deref() == Some("Edit Joint") {
        super::ensure_edit_joint_origins(world).unwrap_or_else(|| super::wait_for_ok_enabled(world))
    } else {
        super::wait_for_ok_enabled(world)
    };
    world
        .click_at(ok.center().expect("OK center"))
        .expect("click OK");
    world.assembly.active_dialog = None;
}

#[when("the user chooses Joint and picks a corner on the first component")]
fn when_choose_joint_pick_first(world: &mut BddWorld) {
    open_place_joint(world);
    pick_origin_for_occ(world, Some("Origin 1"), 1);
}

#[when("the user chooses Joint and picks an origin on each solid")]
fn when_choose_joint_pick_both(world: &mut BddWorld) {
    open_place_joint(world);
    pick_origin_for_occ(world, Some("Origin 1"), 1);
    pick_origin_for_occ(world, Some("Origin 2"), 0);
}

#[when(r#"the user selects an origin point on "LayoutComponent:1""#)]
fn when_select_origin_layout_component(world: &mut BddWorld) {
    pick_origin_for_occ(world, Some("Origin 1"), 0);
}

#[when(
    regex = r#"^(?:the user selects an origin point on the first component occurrence|(?:the user )?selects an origin on the movable occurrence)$"#
)]
fn when_select_first_or_movable_origin(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let idx = if step.value.contains("movable") { 1 } else { 0 };
    pick_origin_for_occ(world, Some("Origin 1"), idx);
}

#[when(
    regex = r#"^(?:the user selects an origin point on the second component occurrence|the user picks a corner on the second component|(?:the user )?selects an origin on the(?: already connected)? grounded occurrence)$"#
)]
fn when_select_second_or_grounded_origin(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let idx = if step.value.contains("grounded") || step.value.contains("second component") {
        0
    } else {
        1
    };
    pick_origin_for_occ(world, None, idx);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
    while std::time::Instant::now() < deadline {
        if let Ok(nodes) = world.query_widgets() {
            let has_confirm =
                crate::a11y::find_widget_by_name(&nodes, "Joint Confirmation").is_some();
            let ok_enabled =
                crate::a11y::find_widget_by_name(&nodes, "OK").is_some_and(|n| n.enabled);
            if has_confirm || ok_enabled {
                super::a11y_cache::store(world, nodes);
                return;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}

#[when("the user picks a different visible corner on the movable occurrence")]
fn when_pick_different_movable_corner(world: &mut BddWorld) {
    pick_origin_for_occ(world, Some("Origin 1"), 1);
}

#[when("activates the first Connect selector and picks the captured component corner")]
fn when_activate_first_connect_and_pick_captured(world: &mut BddWorld) {
    pick_origin_for_occ(world, Some("Origin 1"), 1);
}

#[when(
    regex = r#"^(?:the user )?(?:selects|chooses) "?(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"? from the Type list$"#
)]
fn when_select_type_from_list(world: &mut BddWorld, kind_name: String) {
    select_joint_type_gui(world, &kind_name);
}

#[when("changes the resolved joint Type to Rotational")]
fn when_change_resolved_type_rotational(world: &mut BddWorld) {
    select_joint_type_gui(world, "Rotational");
}

#[when("the user changes Type to Rotational and opens Limits")]
fn when_change_type_rotational_open_limits(world: &mut BddWorld) {
    select_joint_type_gui(world, "Rotational");
    click_widget_live(world, "Limits");
}

#[when(regex = r#"^(?:the user )?(?:opens the Limits tab|opens Limits|selects Limits)$"#)]
fn when_open_limits_tab(world: &mut BddWorld) {
    click_widget_live(world, "Limits");
}
#[when(regex = r#"^(?:the user )?(?:checks Angular Start|checks Angular Start and Angular End)$"#)]
fn when_check_angular_start(world: &mut BddWorld) {
    click_widget_live(world, "Start");
}
#[when(regex = r#"^(?:the user )?checks Angular End$"#)]
fn when_check_angular_end(world: &mut BddWorld) {
    click_widget_live(world, "End");
}

#[when("clears Angular Start")]
fn when_clear_angular_start(world: &mut BddWorld) {
    click_widget_live(world, "Start");
}

#[when("the user edits an angular limit value")]
fn when_edit_angular_limit(world: &mut BddWorld) {
    replace_field_text(world, "Angular End", "45 deg");
}

#[when("the user enters minus 30 degrees for Angular Start and 30 degrees for Angular End")]
fn when_enter_angular_neg30_30(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["Angular Start", "Angular End"]);
    super::type_into_center(
        world,
        found[0].center().expect("Angular Start"),
        "Angular Start",
        "-30 deg",
    );
    super::type_into_center(
        world,
        found[1].center().expect("Angular End"),
        "Angular End",
        "30 deg",
    );
}

#[when("the user enters minus 30 degrees for Angular End and confirms the joint edit")]
fn when_enter_angular_end_neg30_confirm(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["Angular End", "OK"]);
    super::type_into_center(
        world,
        found[0].center().expect("Angular End"),
        "Angular End",
        "-30 deg",
    );
    world
        .click_at(found[1].center().expect("OK"))
        .expect("click OK");
    world.assembly.active_dialog = None;
}

#[when("enters 45 degrees in Angular Current")]
fn when_enter_45_angular_current(world: &mut BddWorld) {
    replace_field_text(world, "Current (i)", "45 deg");
}

#[when("the user checks Linear Start")]
fn when_check_linear_start(world: &mut BddWorld) {
    click_last_widget(world, "Start");
}

#[when("the user clears Linear Start")]
fn when_clear_linear_start(world: &mut BddWorld) {
    click_last_widget(world, "Start");
}

#[when("the user clears Linear Start and confirms the joint")]
fn when_clear_linear_start_confirm(world: &mut BddWorld) {
    click_last_widget(world, "Start");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:checks Linear End and enters 5 mm|enables the linear End limit and enters 5 mm)$"#
)]
fn when_enable_linear_end_5(world: &mut BddWorld) {
    if world.find_widget("Linear End").is_err() {
        click_widget_live(world, "Limits");
    }
    click_last_widget(world, "End");
    replace_field_text(world, "Linear End", "5 mm");
}

#[when(regex = r#"^enables [Ll]inear Start and enters (10|15) mm$"#)]
fn when_enable_linear_start_val(world: &mut BddWorld, val: String) {
    if world.find_widget("Linear Start").is_err() {
        click_widget_live(world, "Limits");
    }
    click_last_widget(world, "Start");
    replace_field_text(world, "Linear Start", &format!("{val} mm"));
    super::ensure_edit_joint_origins(world);
    if world.find_widget("Linear Start").is_err() {
        click_widget_live(world, "Limits");
    }
}

#[when(regex = r#"^enters 10 mm (?:in|for) [Ll]inear Current$"#)]
fn when_enter_linear_current_10(world: &mut BddWorld) {
    click_last_widget(world, "Current (i)");
    let ctrl = crate::named_key_keysym("ctrl").expect("ctrl keysym");
    let key_a = crate::named_key_keysym("a").expect("a keysym");
    world.key_combo(&[ctrl], key_a).expect("select all");
    world.tap_key("BackSpace").expect("clear");
    world.type_text("10 mm").expect("type 10 mm");
}

#[when(
    regex = r#"^the user (?:opens|reopens) (?:Edit Joint|the joint(?: from the model browser)? for editing)$"#
)]
fn when_open_edit_joint(world: &mut BddWorld) {
    open_edit_joint(world);
}

#[when("the user chooses Edit")]
fn when_choose_edit_from_open_menu(world: &mut BddWorld) {
    if world.find_widget("Edit").is_ok() {
        click_widget_live(world, "Edit");
        wait_for_widget(world, "Edit Joint");
        super::ensure_edit_joint_origins(world);
        world.assembly.active_dialog = Some("Edit Joint".into());
    } else {
        open_edit_joint(world);
    }
}

#[when(
    regex = r#"^(?:the user )?(?:opens|reopens) (?:Edit Joint and selects Limits|the joint's Limits(?: tab)?)$"#
)]
fn when_open_edit_joint_limits(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user opens Edit Joint on Limits and checks Angular Start")]
fn when_open_edit_limits_check_angular_start(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Limits");
    click_widget_live(world, "Start");
}

#[when("the user chooses No")]
fn when_choose_no_prompt(world: &mut BddWorld) {
    super::fast_click(world, "No");
}

#[when(
    regex = r#"^the user (?:opens Edit Joint and changes Type to|edits the joint and changes its type to) (Rigid|Rotational|Slider|Cylindrical|Planar|Ball)$"#
)]
fn when_edit_joint_change_type(world: &mut BddWorld, kind_name: String) {
    open_edit_joint(world);
    let _ = super::ensure_edit_joint_origins(world);
    select_joint_type_gui(world, &kind_name);
}

#[when("edits the joint again and changes its type to Rotational")]
fn when_edit_joint_again_rotational(world: &mut BddWorld) {
    open_edit_joint(world);
    select_joint_type_gui(world, "Rotational");
}

#[when("the user edits the joint, changes its type to Planar and confirms")]
fn when_edit_joint_planar_confirm(world: &mut BddWorld) {
    open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    select_joint_type_gui(world, "Planar");
    super::fast_click(world, "OK");
    world.assembly.active_dialog = None;
}

#[when(r#"the user opens Edit Joint and enters "Capture Cylindrical" in Name"#)]
fn when_edit_joint_name_capture(world: &mut BddWorld) {
    open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    replace_field_text(world, "Name", "Capture Cylindrical");
}

#[when(r#"the user replaces Name with "Temporary joint" and cancels the edit"#)]
fn when_replace_name_cancel(world: &mut BddWorld) {
    replace_field_text(world, "Name", "Temporary joint");
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when(regex = r#"^the user opens Edit Joint and replaces Gap with (minus 5|10) mm$"#)]
fn when_edit_joint_replace_gap(world: &mut BddWorld, val: String) {
    open_edit_joint(world);
    let formatted = if val == "minus 5" { "-5 mm" } else { "10 mm" };
    replace_field_text(world, "Gap", formatted);
}

#[when("the user opens Edit Joint and checks Suppress")]
fn when_edit_joint_check_suppress(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Suppress");
}

#[when("checks Suppress")]
fn when_check_suppress(world: &mut BddWorld) {
    click_widget_live(world, "Suppress");
}

#[when("the user opens Edit Joint and activates the first Connect origin selector")]
fn when_edit_joint_activate_first_connect(world: &mut BddWorld) {
    open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    click_widget_live(world, "Origin 1");
}

#[when(
    "the user opens Edit Joint, activates the first Connect origin selector, and picks the captured component corner"
)]
fn when_edit_joint_replace_origin_captured(world: &mut BddWorld) {
    open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    pick_origin_for_occ(world, Some("Origin 1"), 1);
}

#[when("the user clears Automatic Playing and selects the Animate play control")]
fn when_clear_auto_play_and_animate(world: &mut BddWorld) {
    if world.find_widget("Automatic Playing").is_err() {
        click_last_widget(world, "Joint");
    }
    click_widget_live(world, "Automatic Playing");
    click_widget_live(world, "Animate");
}
