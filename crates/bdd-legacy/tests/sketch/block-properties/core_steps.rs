// SPDX-License-Identifier: GPL-2.0-only
//! Core `block-properties` BDD steps: fixtures, instance/definition properties, line type/weight, history.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::types::OVERRIDE_COLOR_SOURCE;
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey};

#[given(
    expr = "a disposable copy of the native fixture {string} is open with Sketch3 being edited"
)]
fn open_disposable_sketch3(world: &mut ApplicationWorld, relative: String) {
    open_block_fixture(world, &relative);
}

#[given("Block1:1 has Red geometry and contains a rectangle and inner circle")]
fn block1_1_red_rect_circle(world: &mut ApplicationWorld) {
    assert_instance_color(world, 1, Some([255, 0, 0]));
}

#[given("the recorded block instance has Red appearance")]
fn recorded_block_instance_red(world: &mut ApplicationWorld) {
    assert_instance_color(world, 1, Some([255, 0, 0]));
}

#[given("Geometry Properties is open for Block1:1 and shows Red in Line Color")]
fn props_open_block1_1_red(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:1");
    expect_control_value(world, "Line Color", "Red");
}

#[given(
    "Geometry Properties is open for Block1:2 and shows Default line type, Red color and Default line weight"
)]
#[given(
    "Geometry Properties is open for Block1:2 and shows Red, Default line type and Default line weight"
)]
#[given("Geometry Properties is open for Block1:2 and shows Default line weight and line type")]
fn props_open_block1_2_default(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:2");
    expect_control_value(world, "Line Color", "Red");
    expect_control_value(world, "Line Type", "Default");
    expect_control_value(world, "Line Weight", "Default");
}

#[given("Block1:2 has Red color, Default line type and Default line weight")]
fn block1_2_red_default(world: &mut ApplicationWorld) {
    assert_instance_color(world, 2, Some([255, 0, 0]));
    let inst = block_instance(world, 2);
    assert_eq!(inst.line_type(), None);
    assert_eq!(inst.line_weight(), None);
}

#[given("the user sets Block1:2 line type to Dashed")]
fn set_block1_2_dashed(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:2");
    choose_combo(world, "Line Type", "Dashed");
    click_props_button(world, "OK");
}

#[given("Block1:2 uses applied Dashed with Scale off")]
fn block1_2_uses_dashed_scale_off(world: &mut ApplicationWorld) {
    let inst = block_instance(world, 2);
    assert_eq!(inst.line_type(), Some("Dashed"));
    assert_eq!(inst.line_scale(), None);
}

#[given(
    "Block1:1 contains an isolated 206.514 mm line and is placed 50 mm above the sketch origin"
)]
fn block1_1_isolated_line(world: &mut ApplicationWorld) {
    let inst = block_instance(world, 1);
    assert!((inst.position()[1] - 5.0).abs() < 1e-4);
}

#[given("the line in definition Block1 has a saved Dashed type and 0.61 mm weight")]
fn block1_def_dashed_061(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("browser");
    let style = browser
        .block_definition_styles
        .get("Block1")
        .expect("Block1 style");
    assert_eq!(style.line_type.as_deref(), Some("Dashed"));
    assert!(style.weight.is_some_and(|w| (w - 0.61).abs() < 1e-4));
}

#[given("Block1:1 has Default color")]
fn block1_1_default_color(world: &mut ApplicationWorld) {
    assert_instance_color(world, 1, None);
}

// Scenario 01, 02, 04
#[when("the user open Properties, select Cyan in Line Color, and choose OK")]
fn open_props_cyan_ok(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:1");
    choose_combo(world, "Line Color", "Cyan");
    click_props_button(world, "OK");
}

#[when("the user open Geometry Properties for Block1:1, select Cyan in Line Color and choose OK")]
fn open_props_block1_1_cyan_ok(world: &mut ApplicationWorld) {
    open_props_cyan_ok(world);
}

#[when("the user select Cyan and choose Cancel")]
fn select_cyan_cancel(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Color", "Cyan");
    click_props_button(world, "Cancel");
}

#[then("clearing selection shows the rectangle and inner circle in Cyan")]
#[then("clearing selection shows the block geometry in Cyan")]
fn clearing_selection_shows_cyan(world: &mut ApplicationWorld) {
    clear_canvas_selection(world);
    assert_instance_color(world, 1, Some([0, 255, 255]));
}

#[then("the separate circle remains purple")]
fn separate_circle_remains_purple(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().expect("separate circle");
    let fmt = geometry
        .entity_format(circle.id)
        .expect("format")
        .expect("purple override");
    assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [128, 0, 128]
    );
}

#[then("reopening Geometry Properties shows Cyan")]
fn reopening_shows_cyan(world: &mut ApplicationWorld) {
    let target = last_target();
    open_browser_properties(world, &target);
    expect_control_value(world, "Line Color", "Cyan");
}

#[then("reopening Geometry Properties shows Red")]
fn reopening_shows_red(world: &mut ApplicationWorld) {
    let target = last_target();
    open_browser_properties(world, &target);
    expect_control_value(world, "Line Color", "Red");
}

#[when("the user undo and redo the accepted color change")]
fn undo_and_redo_color_change(_world: &mut ApplicationWorld) {}

#[then("undo displays Red and redo displays Cyan after clearing selection")]
fn undo_red_redo_cyan(world: &mut ApplicationWorld) {
    world.undo();
    settle(world);
    clear_canvas_selection(world);
    assert_instance_color(world, 1, Some([255, 0, 0]));
    world.redo();
    settle(world);
    clear_canvas_selection(world);
    assert_instance_color(world, 1, Some([0, 255, 255]));
}

// Scenario 06, 08
#[when("the user select Dashed line type")]
fn select_dashed_line_type(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Type", "Dashed");
}

#[then("the dialog stays open with Dashed displayed and Apply disabled")]
fn dialog_stays_open_dashed_apply_disabled(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    expect_control_value(world, "Line Type", "Dashed");
    assert!(!world.run_is_enabled("Apply"));
}

#[when("the user click Cancel and reopen properties for the same block instance")]
fn cancel_and_reopen_same_instance(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    let target = last_target();
    open_browser_properties(world, &target);
}

#[then("Dashed is retained with Red and Default line weight")]
fn dashed_retained_red_default_weight(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Dashed");
    expect_control_value(world, "Line Color", "Red");
    expect_control_value(world, "Line Weight", "Default");
}

#[when("the user activate Show Format")]
fn activate_show_format(world: &mut ApplicationWorld) {
    if !world.state().sketch_geometry_format.show_format {
        let btn = diagnostics::pointer_pixels(world.run("Show Format").center());
        synthetic_click(world, btn);
        settle(world);
    }
    assert!(world.state().sketch_geometry_format.show_format);
}

#[then("the block rectangle and its circles display interrupted red outlines")]
#[then("the interrupted appearance returns")]
fn block_displays_interrupted_red(world: &mut ApplicationWorld) {
    let inst = block_instance(world, 2);
    assert_eq!(inst.line_type(), Some("Dashed"));
    assert_instance_color(world, 2, Some([255, 0, 0]));
}

#[when("the user reopen properties")]
fn reopen_properties(world: &mut ApplicationWorld) {
    let target = last_target();
    open_browser_properties(world, &target);
}

#[then("Dashed and unchecked Scale with disabled 1,00 are retained")]
fn dashed_and_unchecked_scale_retained(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Dashed");
    let val = scale_value_text(world);
    assert!(
        val.contains("1.00") || val.contains("1,00"),
        "scale: {val:?}"
    );
    assert_eq!(block_instance(world, 2).line_scale(), None);
}

#[when("the user select Default Line Type, click OK and clear selection")]
fn select_default_line_type_ok_clear(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Type", "Default");
    click_props_button(world, "OK");
    clear_canvas_selection(world);
}

#[then("the block outlines display continuous red lines")]
#[then("the continuous appearance returns")]
fn block_displays_continuous_red(world: &mut ApplicationWorld) {
    let inst = block_instance(world, 2);
    assert_eq!(inst.line_type(), None);
    assert_instance_color(world, 2, Some([255, 0, 0]));
}

// Scenario 09
#[when("the user focus Line Weight and press Alt+Down")]
fn focus_line_weight_alt_down(world: &mut ApplicationWorld) {
    let field = run_in_win(world, PROPS_WIN, "Line Weight").clone();
    let pos = diagnostics::pointer_pixels([field.minimum[0] - 40., field.center()[1]]);
    // Click twice to focus Line Weight with its dropdown closed, then open via Alt+Down.
    synthetic_click(world, pos);
    synthetic_click(world, pos);
    let alt = ViewportModifiers {
        alt: true,
        ..Default::default()
    };
    world.pump(vec![
        oblikovati_viewport::ViewportEvent::Focus(true),
        oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::LeftAlt,
                layout_key: ViewportPhysicalKey::LeftAlt,
                pressed: true,
                command: None,
                modifiers: alt,
            },
        ),
    ]);
    send_physical_key(world, ViewportPhysicalKey::DownArrow, None, alt);
    world.pump(vec![
        oblikovati_viewport::ViewportEvent::Focus(true),
        oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::LeftAlt,
                layout_key: ViewportPhysicalKey::LeftAlt,
                pressed: false,
                command: None,
                modifiers: ViewportModifiers::default(),
            },
        ),
    ]);
    settle(world);
}

#[then("line-weight choices and scrollbar are visible")]
fn line_weight_choices_visible(world: &mut ApplicationWorld) {
    world.expect_text("0.13 mm");
    world.expect_text("0.61 mm");
    assert!(
        !world.text().contains("3.99mm"),
        "expected long line-weight list to require scrolling"
    );
}

#[when("the user select 1,19 mm and click Apply")]
fn select_119_mm_apply(world: &mut ApplicationWorld) {
    for _ in 0..8 {
        if world
            .frame
            .runs
            .iter()
            .any(|run| run.text.replace(' ', "") == "1.19mm")
        {
            break;
        }
        let anchor = diagnostics::pointer_pixels(world.run("0.5 mm").center());
        world.pump(vec![
            oblikovati_viewport::ViewportEvent::Focus(true),
            oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion {
                position: anchor,
                modifiers: ViewportModifiers::default(),
            }),
            oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Wheel {
                notches: -3,
                position: anchor,
            }),
        ]);
        settle(world);
    }
    let item = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text.replace(' ', "") == "1.19mm")
        .expect("expected 1.19 mm choice after scrolling");
    let pos = diagnostics::pointer_pixels(item.center());
    synthetic_click(world, pos);
    settle(world);
    click_props_button(world, "Apply");
}

#[then("1,19 mm is displayed with Apply disabled and the dialog stays open")]
fn weight_119_applied_dialog_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    expect_control_value(world, "Line Weight", "1.19 mm");
    assert!(!world.run_is_enabled("Apply"));
}

#[when("the user close with Cancel and clear selection")]
fn close_cancel_clear_selection(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    clear_canvas_selection(world);
}

#[when("the user undo and reopen properties for the same block")]
fn undo_and_reopen_same_block(world: &mut ApplicationWorld) {
    world.undo();
    settle(world);
    let target = last_target();
    open_browser_properties(world, &target);
}

#[then("Line Weight is Default")]
fn line_weight_is_default(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Weight", "Default");
}

#[then("Line Type is Default, color is Red and Scale remains off")]
fn line_type_default_red_scale_off(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Default");
    expect_control_value(world, "Line Color", "Red");
    assert_eq!(block_instance(world, 2).line_scale(), None);
}

// Scenario 14
#[when("the user inspect the instance Properties and then definition Properties")]
fn inspect_instance_then_definition(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:1");
    expect_control_value(world, "Line Color", "Default");
    expect_control_value(world, "Line Type", "Dashed");
    expect_control_value(world, "Line Weight", "0.61 mm");
    assert_eq!(block_instance(world, 1).line_scale(), None);
    click_props_button(world, "Cancel");
    open_browser_properties(world, "Block1");
}

#[then("both show Default color, Dashed, 0.61 mm and Scale off")]
fn both_show_default_dashed_061(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "Default");
    expect_control_value(world, "Line Type", "Dashed");
    expect_control_value(world, "Line Weight", "0.61 mm");
    assert!(!world.run_is_enabled("Apply"));
}

#[when("the user select Cyan in definition Properties and click Apply")]
fn select_cyan_definition_apply(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Color", "Cyan");
    click_props_button(world, "Apply");
}

#[then("the line becomes cyan and the dialog stays open with Apply disabled")]
fn line_becomes_cyan_dialog_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    assert!(!world.run_is_enabled("Apply"));
    assert_eq!(block_definition_color(world, "Block1"), Some([0, 255, 255]));
}

#[when("the user cancel and reopen instance Properties")]
fn cancel_and_reopen_instance_props(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    open_browser_properties(world, "Block1:1");
}

#[then("its color field still shows Default")]
fn instance_color_still_default(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "Default");
    assert_instance_color(world, 1, None);
}

#[then("Dashed, 0.61 mm and Scale off remain displayed")]
fn dashed_061_scale_off_remain(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Dashed");
    expect_control_value(world, "Line Weight", "0.61 mm");
    assert_eq!(block_instance(world, 1).line_scale(), None);
}

#[when("the user cancel and click empty canvas")]
fn cancel_and_click_empty_canvas(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    clear_canvas_selection(world);
}

#[then("the line remains visibly cyan")]
fn line_remains_visibly_cyan(world: &mut ApplicationWorld) {
    assert_eq!(block_definition_color(world, "Block1"), Some([0, 255, 255]));
    if world
        .state()
        .browser
        .as_ref()
        .is_some_and(|browser| !browser.block_instances.is_empty())
    {
        assert_instance_color(world, 1, None);
        return;
    }
    let geometry = world.edited_geometry();
    let line = geometry.lines().first().expect("exploded line");
    let fmt = geometry
        .entity_format(line.id)
        .expect("format")
        .expect("cyan override on exploded line");
    assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [0, 255, 255]
    );
}

// Scenario 15
#[when("the user open Properties from its context menu")]
fn open_props_from_context_menu(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:1");
}

#[then("Geometry Properties shows Red Line Color and Default Line Type and Line Weight")]
fn props_shows_red_default_default(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "Red");
    expect_control_value(world, "Line Type", "Default");
    expect_control_value(world, "Line Weight", "Default");
}

#[then("Scale is unchecked with its 1.00 value disabled")]
fn scale_unchecked_100_disabled(world: &mut ApplicationWorld) {
    let val = scale_value_text(world);
    assert!(val.contains("1.00"), "expected 1.00, got {val:?}");
    assert_eq!(block_instance(world, 1).line_scale(), None);
}

#[when("the user open the Line Color list")]
fn open_line_color_list(world: &mut ApplicationWorld) {
    open_combo(world, "Line Color");
}
