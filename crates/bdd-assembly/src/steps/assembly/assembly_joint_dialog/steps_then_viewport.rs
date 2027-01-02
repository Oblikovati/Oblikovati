// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows for a joint: the preview, the ring, the arrow, the values, and the places of
//! the components (#4302, #4378).

use super::{
    latest_joint,
    steps_browser::assert_joint_entry,
    view_memory::{
        SLIDE, TURN, assert_annotation, assert_driven, assert_moved, assert_original_places,
        assert_preview, assert_preview_changed, assert_view_has,
    },
};
use crate::{steps::shell::live_controls::eventually, world::BddWorld};
use cucumber::then;

#[then(
    regex = r#"^(?:the software (?:shows|displays|previews) (?:a translucent moved-component preview|a moved translucent component)|a translucent component preview appears in a changed position|a translucent preview shows the component in a changed pose|a changed component preview appears|the viewport (?:displays a translucent component preview in a changed position|shows a changed component preview and OK is enabled))$"#
)]
fn then_preview_is_shown(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    if step.value.contains("OK is enabled") {
        let _ = super::wait_for_ok_enabled(world);
    }
    assert_preview(world, true);
}

#[then(
    regex = r#"^(?:a translucent component preview appears in a changed pose|a different translucent component pose is previewed|the translucent preview changes to a different pose)$"#
)]
fn then_preview_has_another_pose(world: &mut BddWorld) {
    assert_preview_changed(world, false);
}

#[then("the preview returns to the previous pose")]
fn then_preview_goes_back(world: &mut BddWorld) {
    assert_preview_changed(world, true);
}

#[then(
    regex = r#"^(?:the preview disappears and the components? returns? to (?:its previous visible position|their original visible arrangement)|the original visible (?:component )?arrangement returns(?: and the browser retains the minus 5 mm joint entry)?)$"#
)]
fn then_edit_preview_is_gone(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::assert_all_widgets_absent(world, &["Edit Joint"]);
    assert_preview(world, false);
    assert_moved(world, "Edit Joint", false);
    if step.value.contains("minus 5 mm") {
        assert_joint_entry(world, &step.value);
    }
}

#[then("the solids return to their arrangement before the preview")]
fn then_place_preview_is_gone(world: &mut BddWorld) {
    assert_preview(world, false);
    assert_moved(world, "Place Joint", false);
}

#[then(
    "the software displays a translucent moved-component preview with angular and linear manipulators"
)]
fn then_preview_with_manipulators(world: &mut BddWorld) {
    assert_preview(world, true);
    then_ring_and_arrow(world);
}

#[then(
    regex = r#"^(?:an angular (?:joint )?manipulator (?:is visible at the joint origin|appears in the viewport))$"#
)]
fn then_ring(world: &mut BddWorld) {
    assert_view_has(world, TURN, true);
    assert_view_has(world, SLIDE, false);
}

#[then("the viewport shows a linear joint manipulator")]
fn then_arrow(world: &mut BddWorld) {
    assert_view_has(world, SLIDE, true);
    assert_view_has(world, TURN, false);
}

#[then(
    regex = r#"^(?:the viewport shows angular and axial joint manipulators|the joint preview shows an angular ring and a linear arrow)$"#
)]
fn then_ring_and_arrow(world: &mut BddWorld) {
    assert_view_has(world, TURN, true);
    assert_view_has(world, SLIDE, true);
}

#[then(
    regex = r#"^(?:the field displays (?:10 mm|45 degrees) and )?the viewport (?:dimension preview |(?:angular )?annotation )?(?:displays|shows|remains at) (?:a )?(minus )?(\d+)[ -](mm|degrees?)(?: (?:limit|linear|angular))?(?: annotation)?(?: at the joint)?(?: while editing (?:Linear|Angular))?$"#
)]
fn then_value_at_the_joint(
    world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
    minus: String,
    number: String,
    unit: String,
) {
    let sign = if minus.is_empty() { "" } else { "-" };
    let (unit, color) = match unit.as_str() {
        "mm" => ("mm", SLIDE),
        _ => ("deg", TURN),
    };
    if step.value.starts_with("the field displays") {
        assert_field_displays(world, &format!("{number} {unit}"));
    }
    assert_annotation(world, &format!("{sign}{number}.000 {unit}"), color);
}

/// The field where the scenario typed the value has it.
fn assert_field_displays(world: &BddWorld, value: &str) {
    eventually(value, || {
        let nodes = world.query_widgets()?;
        let mut fields = nodes.iter().filter(|node| node.role == "text");
        let is_shown = fields.any(|node| node.value == value);
        match is_shown {
            true => Ok(()),
            false => Err(format!("expected a field with the text {value:?}")),
        }
    });
}

#[then("an angle annotation and arc appear near the joint origin")]
fn then_edited_angle_is_shown(world: &mut BddWorld) {
    assert_annotation(world, "45.000 deg", TURN);
}

/// The step that types the two values examines the annotation of the first one.
#[then(
    "the viewport displays the corresponding angular limit annotation while each value is edited"
)]
fn then_each_limit_is_shown(world: &mut BddWorld) {
    assert_annotation(world, "30.000 deg", TURN);
}

#[then(
    regex = r#"^(?:the software retains the accepted component pose|the accepted component remains in its new pose|the solid arrangement changes to the solved position|the component arrangement reflects the accepted joint|the movable occurrence moves into the connected pose)$"#
)]
fn then_joint_moved_the_component(world: &mut BddWorld) {
    assert_preview(world, false);
    assert_moved(world, "Place Joint", true);
}

#[then("the movable occurrence returns to its original position")]
fn then_suppressed_joint_moved_nothing(world: &mut BddWorld) {
    assert_preview(world, false);
    assert_moved(world, "Place Joint", false);
}

#[then("the component returns to its original visible pose")]
fn then_edit_restored_the_pose(world: &mut BddWorld) {
    assert_preview(world, false);
    assert_original_places(world, "Edit Joint");
}

#[then(regex = r#"^the ungrounded component (?:changes its visible position|visibly shifts)$"#)]
fn then_drive_shows_a_motion(world: &mut BddWorld) {
    assert_driven(world, true);
}

#[then("the component returns to its earlier visible position")]
fn then_drive_shows_the_start(world: &mut BddWorld) {
    assert_driven(world, false);
}

#[then(
    regex = r#"^the (?:component|solid|movable solid) returns to its (?:position before Drive|pre-Drive (?:pose|position)(?: and Lock remains checked)?)$"#
)]
fn then_drive_moved_nothing(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::assert_all_widgets_absent(world, &["Drive Joint"]);
    assert_moved(world, "Drive Joint", false);
    if step.value.contains("Lock remains checked") {
        assert!(latest_joint(world).locked, "expected Lock checked");
    }
}

#[then(
    regex = r#"^the (?:solid retains the driven pose and angular Current displays minus 60 degrees|ungrounded solid retains its rotated pose)$"#
)]
fn then_drive_moved_the_solid(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::assert_all_widgets_absent(world, &["Drive Joint"]);
    assert_moved(world, "Drive Joint", true);
    if step.value.contains("minus 60 degrees") {
        let turn = latest_joint(world).angular_position.to_degrees();
        assert!((turn + 60.0).abs() < 1e-3, "expected -60 deg, got {turn}");
    }
}

#[then(
    regex = r#"^the (?:movable|ungrounded) solid visibly rotates(?: and no solve conflict is shown)?$"#
)]
fn then_modify_moved_the_solid(world: &mut BddWorld) {
    super::assert_all_widgets_absent(world, &["Joint Conflict", "Modify Joint"]);
    assert_moved(world, "Modify Joint", true);
}

#[then("the movable solid returns to its previous pose")]
fn then_modify_moved_nothing(world: &mut BddWorld) {
    super::assert_all_widgets_absent(world, &["Joint Conflict", "Modify Joint"]);
    assert_moved(world, "Modify Joint", false);
}
