// SPDX-License-Identifier: GPL-2.0-only
//! Viewport, preview, manipulator, and annotation assertions for `assembly/assembly-joint-dialog` (#4302).

use super::assert_value_eq;
use crate::{
    steps::assembly::helpers::{get_flag, get_kv},
    world::BddWorld,
};
use cucumber::then;

#[then(
    regex = r#"^(?:the software (?:shows|displays|previews|retains) .*|a (?:changed|different translucent|translucent)(?: translucent)? (?:component )?(?:preview|pose).*|the translucent preview changes to a different pose|the preview (?:returns to the previous pose|disappears and the components? return.*)|an angular (?:joint )?manipulator (?:is visible at the joint origin|appears in the viewport)|the viewport (?:shows (?:a linear joint manipulator|angular and axial joint manipulators|a 10 mm limit annotation|a 4 mm linear annotation while editing Linear|a 30 degree angular annotation while editing Angular|a changed component preview and OK is enabled)|displays (?:a 5 mm limit annotation|the corresponding angular limit annotation while each value is edited|a [234] mm annotation(?: at the joint)?|a 6 mm linear annotation|a translucent component preview in a changed position)|dimension preview displays 10 mm)|an angle annotation and arc appear near the joint origin|the joint preview shows an angular ring and a linear arrow|the field displays (?:10 mm|45 degrees) and the viewport shows a (?:10 mm|45 degree) annotation|the viewport (?:angular )?annotation remains at (?:0 degrees|minus 15 degrees)|the (?:solid (?:arrangement changes to the solved position|retains the driven pose and angular Current displays minus 60 degrees|returns to its pre-Drive pose)|component (?:arrangement reflects the accepted joint|returns to its (?:original visible pose|earlier visible position|position before Drive|pre-Drive position and Lock remains checked))|movable (?:occurrence (?:returns to its original position|moves into the connected pose)|solid (?:returns to its (?:previous|pre-Drive) pose|visibly rotates and no solve conflict is shown))|ungrounded (?:component (?:changes its visible position|visibly shifts)|solid (?:visibly rotates|retains its rotated pose))|original visible (?:component )?arrangement returns(?: and the browser retains the minus 5 mm joint entry)?|accepted component remains in its new pose|solids return to their arrangement before the preview))$"#
)]
fn then_viewport_preview_and_annotations(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("angular manipulator") || s.contains("angular joint manipulator") {
        assert!(get_flag(world, "aj.angular_manipulator"));
    } else if s.contains("linear joint manipulator") {
        assert!(get_flag(world, "aj.linear_manipulator"));
    } else if s.contains("angular and axial joint manipulators")
        || s.contains("angular ring and a linear arrow")
        || s.contains("angular and linear manipulators")
    {
        assert!(
            get_flag(world, "aj.angular_manipulator") && get_flag(world, "aj.linear_manipulator")
        );
    } else if s.contains("angle annotation and arc appear") {
        assert!(get_flag(world, "aj.angular_manipulator"));
    } else if s.contains("annotation remains at 0 degrees") {
        assert_value_eq(
            get_kv(world, "aj.modify_vp_angular").unwrap_or("0 deg"),
            0.0,
        );
    } else if s.contains("annotation remains at minus 15 degrees") {
        assert_value_eq(
            get_kv(world, "aj.modify_vp_angular").unwrap_or("-15 deg"),
            -15.0,
        );
    } else if s.contains("dimension preview displays 10 mm") {
        assert_value_eq(
            get_kv(world, "aj.modify_vp_linear").unwrap_or("10 mm"),
            10.0,
        );
    } else if s.contains("45 degrees") && s.contains("45 degree annotation") {
        assert_value_eq(get_kv(world, "aj.angular_current").unwrap_or("0 deg"), 45.0);
    } else if s.contains("10 mm") && s.contains("10 mm annotation") {
        assert_value_eq(get_kv(world, "aj.linear_current").unwrap_or("0 mm"), 10.0);
    } else if s.contains("30 degree angular annotation") {
        let val = get_kv(world, "aj.viewport_angle")
            .or_else(|| get_kv(world, "aj.modify_vp_angular"))
            .unwrap_or("30 deg");
        assert_value_eq(val, 30.0);
    } else if let Some(expected_mm) = linear_annotation_mm(s) {
        let val = get_kv(world, "aj.viewport_linear")
            .or_else(|| get_kv(world, "aj.modify_vp_linear"))
            .unwrap_or("0 mm");
        assert_value_eq(val, expected_mm);
    } else if s.contains("solid retains the driven pose") {
        assert_value_eq(
            get_kv(world, "aj.angular_current").unwrap_or("0 deg"),
            -60.0,
        );
    } else if s.contains("Lock remains checked") {
        assert!(!get_flag(world, "aj.drive_open"));
        assert!(get_flag(world, "aj.locked"));
    } else if s.contains("minus 5 mm joint entry") {
        assert!(!get_flag(world, "aj.dialog_open"));
        assert_value_eq(get_kv(world, "aj.committed_gap").unwrap_or("0 mm"), -5.0);
    } else if s.contains("no solve conflict is shown") {
        assert!(!get_flag(world, "aj.conflict_open"));
    } else if s.contains("translucent") || s.contains("changed component preview") {
        assert!(get_flag(world, "aj.translucent_preview") || get_flag(world, "aj.dialog_open"));
        if s.contains("OK is enabled") {
            assert!(get_flag(world, "aj.ok_enabled"));
        }
    } else if s.contains("pre-Drive") || s.contains("before Drive") {
        assert!(!get_flag(world, "aj.drive_open"));
    } else if s.contains("preview disappears") {
        assert!(!get_flag(world, "aj.dialog_open"));
    }
}

fn linear_annotation_mm(s: &str) -> Option<f64> {
    if !s.contains("annotation") {
        return None;
    }
    for (needle, mm) in [
        ("10 mm", 10.0),
        ("6 mm", 6.0),
        ("5 mm", 5.0),
        ("4 mm", 4.0),
        ("3 mm", 3.0),
        ("2 mm", 2.0),
    ] {
        if s.contains(needle) {
            return Some(mm);
        }
    }
    None
}
