// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiInputEvent, GuiPointerButton, input::apply_input};
use oblikovati_foundation::DatumFeatureId;

fn feature(kind: &'static str) -> GuiBrowserFeature {
    GuiBrowserFeature {
        id: DatumFeatureId(7),
        name: "UCS1".into(),
        suppressed: false,
        extended: None,
        kind,
        perf_summary: None,
    }
}

/// Press the pixel after two frames that give the rows their places.
fn press(kind: &'static str, at: [f32; 2]) -> Vec<GuiShellAction> {
    let mut context = crate::test_context::create();
    context.set_ini_filename(None);
    context.io_mut().display_size = [600., 400.];
    context.io_mut().delta_time = 1. / 60.;
    context.fonts().build_rgba32_texture();
    let press = GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed: true,
    };
    let mut actions = Vec::new();
    for event in [
        GuiInputEvent::PointerMoved(at),
        GuiInputEvent::PointerMoved(at),
        press,
    ] {
        apply_input(context.io_mut(), &event, [1.; 2]);
        let ui = context.frame();
        crate::widget_abi::window_geometry(ui, [8., 8.], [400., 380.], imgui::Condition::Always);
        ui.window("Coordinate system").build(|| {
            draw(
                ui,
                &GuiCommandState::default(),
                &feature(kind),
                &mut actions,
            );
        });
        context.render();
    }
    actions
}

#[test]
fn a_press_on_a_row_selects_this_item_of_the_coordinate_system() {
    let pressed = press(UCS_KIND, [60., 42.]);
    let [GuiShellAction::BrowserChoice { choice, .. }] = pressed.as_slice() else {
        panic!("press on the first row: expected one choice, got {pressed:?}");
    };
    let expected = GuiBrowserChoice::UcsItem {
        feature: DatumFeatureId(7),
        item: OriginItem::YzPlane,
    };
    assert_eq!(*choice, expected);
}

#[test]
fn a_work_plane_has_no_such_rows() {
    assert!(press("Work Plane", [60., 42.]).is_empty());
}
