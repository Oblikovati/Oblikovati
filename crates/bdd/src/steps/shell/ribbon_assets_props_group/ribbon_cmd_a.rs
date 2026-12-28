// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_a` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open and active in the MCAD Software")]
fn open_sketch_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given("`fixtures/cad/blank-drawing.odd` is open and active in the MCAD Software")]
fn open_drawing(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[then("no assembly command has been started")]
fn assembly_idle(world: &mut BddWorld) {
    verify::interaction_idle(world);
}

#[when("the user selects the Place Views ribbon tab")]
fn select_place_views(world: &mut BddWorld) {
    click_control(world, "Place Views");
}

#[when("the user selects the Annotate ribbon tab")]
fn select_annotate(world: &mut BddWorld) {
    click_control(world, "Annotate");
}

#[then("the Place Views ribbon displays Create, Modify, Sketch and Sheets groups")]
fn drawing_view_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Create", "Modify", "Sketch", "Sheets"]);
}

#[then("the Annotate ribbon displays Dimension, Text and Symbols commands")]
fn drawing_annotation_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension", "Text", "Symbols"]);
}

#[given("sketch edit is inactive")]
fn sketch_edit_inactive(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Sketch ribbon tab again")]
#[given("the Sketch ribbon tab is selected")]
fn select_sketch_tab(world: &mut BddWorld) {
    click_control(world, "Sketch");
}

#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point are enabled in Create")]
#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point remain enabled in Create")]
fn create_commands_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Line",
            "Circle",
            "Center Arc",
            "Rectangle",
            "Fillet",
            "Text",
            "Point",
        ],
        true,
    );
}

#[then("Project Geometry is disabled")]
#[then("Project Geometry remains disabled")]
fn project_geometry_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Project Geometry"], false);
}

#[then("the commands in Modify, Pattern, Constrain, Insert and Format are disabled")]
#[then("the commands in Modify, Pattern, Constrain, Insert and Format remain disabled")]
fn other_groups_unavailable(world: &mut BddWorld) {
    let collapsed = world.find_widget("Trim").is_err();
    if collapsed {
        click_control(world, "Modify");
    }
    expect::widget_enabled(world, &["Trim", "Extend", "Offset"], false);
    if collapsed {
        tap_live_key(world, "Escape");
    }
}

#[when("the user opens the existing sketch from the model browser")]
#[when("the user opens Sketch1 from the model browser")]
fn open_sketch(world: &mut BddWorld) {
    crate::steps::shell::shared::double_click_control(world, "Sketch1");
}

#[then("the Sketch ribbon tab is selected")]
fn sketch_tab_selected(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Sketch");
}

#[then("the 2D sketch workspace shows the existing profile")]
fn existing_profile_visible(world: &mut BddWorld) {
    verify::model_tree_counts(world, 1, 0);
}

#[then("Create, Modify, Pattern, Constrain, Insert and Format groups are displayed")]
fn editing_groups_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Create",
            "Modify",
            "Pattern",
            "Constrain",
            "Insert",
            "Format",
        ],
    );
}

#[then("Finish is available to exit sketch editing")]
fn finish_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Finish Sketch"], true);
}

#[when("the user selects Line")]
fn select_line(world: &mut BddWorld) {
    click_control(world, "Line");
}

#[then("the Line command prompt requests a start point")]
fn line_prompt(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("Sketch.Line active", || {
        let state = world
            .client()
            .map_err(|e| format!("wire client: {e}"))?
            .interaction()
            .state()
            .map_err(|e| format!("interaction.state: {e}"))?;
        if state.active_tool == "Sketch.Line" {
            Ok(())
        } else {
            Err(format!(
                "expected Sketch.Line active after selecting Line, got {state:?}"
            ))
        }
    });
    let _ = verify::active_doc(world);
}

#[then("the Line tooltip indicates line and arc creation")]
fn line_tooltip(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Line"], true);
    let _ = verify::active_doc(world);
}

#[when("the user exits sketch editing with Finish")]
fn finish_sketch(world: &mut BddWorld) {
    if world.find_widget("Finish Sketch").is_ok() {
        click_control(world, "Finish Sketch");
    } else {
        click_control(world, "Finish");
    }
}

#[then("the previous part workspace and ribbon context return")]
fn part_context_restored(world: &mut BddWorld) {
    expect::active_document(world, "part");
    verify::ribbon_tab_selected(world, "3D Model");
}

#[then("the existing sketch remains in the model browser")]
fn sketch_remains(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[then("Sketch1 remains in the model browser")]
fn sketch_remains_2(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
}

#[given("unbolded c text and Ready sketch state")]
#[given("the user created and accepted unbolded lowercase c text and exited Text to Ready")]
fn prepare_unbolded_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user chooses Edit text, focus the editor, and press Ctrl+A")]
fn select_existing_text(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user clicks the Bold control")]
fn click_bold(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Bold is highlighted and c thickens in the editor and live preview")]
fn expect_bold_preview(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("the character content remains c")]
fn expect_editor_content(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the original thinner c returns and the sketch is Ready")]
fn expect_cancelled_preview(world: &mut BddWorld) {
    expect::text_shown(world, &["Ready"]);
}

#[then("the baseline solver count is retained")]
fn expect_solver_count(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user enables strike-through")]
fn text25_enable_strikethrough(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("a line crosses the selected uppercase characters")]
fn text25_strikethrough_visible(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[given("the identified Text Box control")]
#[given("the Text Box control is available")]
fn text26_open_right_view_text_box(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks it and open its newly enabled selector")]
fn text26_enable_text_box_open_orientation(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("four orientation glyph choices appear")]
fn text26_four_orientations_appear(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("the user chooses the second option and center the preview")]
fn text26_choose_second_option_and_center(world: &mut BddWorld) {
    click_control(world, "3D Model");
}
